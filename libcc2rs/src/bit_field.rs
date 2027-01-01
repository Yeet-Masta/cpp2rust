// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::marker::PhantomData;

use crate::rc::Ptr;

// The value of a bit-field, which is in the lowest `width` bits of `bits`.
pub trait BitField: Copy {
    fn from_bits(bits: u64, width: u32) -> Self;
    fn to_bits(self) -> u64;
}

macro_rules! impl_bit_field {
    ($($ty:ty),*) => {$(
        impl BitField for $ty {
            #[inline]
            fn from_bits(bits: u64, width: u32) -> Self {
                // The highest bit is the sign of a signed value.
                let unused = <$ty>::BITS - width.min(<$ty>::BITS);
                ((bits as $ty) << unused) >> unused
            }
            #[inline]
            fn to_bits(self) -> u64 {
                self as u64
            }
        }
    )*};
}

impl_bit_field!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);

impl BitField for bool {
    #[inline]
    fn from_bits(bits: u64, _width: u32) -> Self {
        bits & 1 != 0
    }
    #[inline]
    fn to_bits(self) -> u64 {
        self as u64
    }
}

// The bytes that have adjacent bit-fields, from the lowest bit of the first one
// on, as in the ABI of little-endian targets.
pub trait BitStorage {
    fn bits<T: BitField>(&self, offset: usize, width: u32) -> T;
    fn set_bits<T: BitField>(&mut self, offset: usize, width: u32, value: T);

    #[inline]
    fn with_bits<T: BitField>(mut self, offset: usize, width: u32, value: T) -> Self
    where
        Self: Sized,
    {
        self.set_bits(offset, width, value);
        self
    }
}

#[inline]
fn bytes_of(offset: usize, width: u32) -> std::ops::Range<usize> {
    offset / 8..(offset + width as usize).div_ceil(8)
}

impl BitStorage for [u8] {
    #[inline]
    fn bits<T: BitField>(&self, offset: usize, width: u32) -> T {
        let bytes = &self[bytes_of(offset, width)];
        let value = bytes
            .iter()
            .rev()
            .fold(0u128, |value, &byte| (value << 8) | u128::from(byte));
        let mask = (1u128 << width) - 1;
        T::from_bits(((value >> (offset % 8)) & mask) as u64, width)
    }

    #[inline]
    fn set_bits<T: BitField>(&mut self, offset: usize, width: u32, value: T) {
        let mask = ((1u128 << width) - 1) << (offset % 8);
        let value = (u128::from(value.to_bits()) << (offset % 8)) & mask;
        for (i, byte) in self[bytes_of(offset, width)].iter_mut().enumerate() {
            *byte = (*byte & !(mask >> (8 * i)) as u8) | (value >> (8 * i)) as u8;
        }
    }
}

impl<const N: usize> BitStorage for [u8; N] {
    #[inline]
    fn bits<T: BitField>(&self, offset: usize, width: u32) -> T {
        self.as_slice().bits(offset, width)
    }

    #[inline]
    fn set_bits<T: BitField>(&mut self, offset: usize, width: u32, value: T) {
        self.as_mut_slice().set_bits(offset, width, value);
    }
}

/// A pointer to a bit-field of a union, which are the lowest bits of its bytes.
#[derive(Clone)]
pub struct BitsPtr<T> {
    bytes: Ptr<u8>,
    width: u32,
    ty: PhantomData<T>,
}

impl<T: BitField> BitsPtr<T> {
    pub fn new(bytes: Ptr<u8>, width: u32) -> Self {
        Self {
            bytes,
            width,
            ty: PhantomData,
        }
    }

    fn storage(&self) -> Vec<u8> {
        bytes_of(0, self.width)
            .map(|i| self.bytes.offset(i).read())
            .collect()
    }

    pub fn read(&self) -> T {
        self.storage().as_slice().bits(0, self.width)
    }

    pub fn write(&self, value: T) {
        let mut storage = self.storage();
        storage.as_mut_slice().set_bits(0, self.width, value);
        self.bytes.write_array(storage);
    }

    pub fn with_mut<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let mut value = self.read();
        let result = f(&mut value);
        self.write(value);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_packed() {
        let bytes = [0u8; 4]
            .with_bits::<u32>(0, 3, 13)
            .with_bits::<i32>(3, 5, -9)
            .with_bits::<bool>(8, 1, true)
            .with_bits::<u32>(9, 23, u32::MAX);
        assert_eq!(bytes, [5 | (23 << 3), 0xff, 0xff, 0xff]);
        assert_eq!(bytes.bits::<u32>(0, 3), 5);
        assert_eq!(bytes.bits::<i32>(3, 5), -9);
        assert!(bytes.bits::<bool>(8, 1));
        assert_eq!(bytes.bits::<u32>(9, 23), 0x7f_ffff);
    }

    #[test]
    fn other_bits_are_kept() {
        let mut bytes = [0xffu8; 9];
        bytes.set_bits::<u64>(5, 64, 0);
        assert_eq!(bytes, [0x1f, 0, 0, 0, 0, 0, 0, 0, 0xe0]);
        assert_eq!(bytes.bits::<i64>(5, 64), 0);
        bytes.set_bits::<i64>(5, 64, i64::MIN);
        assert_eq!(bytes.bits::<i64>(5, 64), i64::MIN);
    }
}
