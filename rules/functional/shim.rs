// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{ByteRepr, CChar, StringChars, ZeroInitialization, ZeroInitializationUnsafe};

// [basic.string.hash]: std::hash<std::string>, with the values of libstdc++,
// which are the MurmurHash64A of the characters.
#[derive(Default, Clone, Copy)]
pub struct StringHash;

impl ByteRepr for StringHash {
    const IS_OBJECT: bool = true;
}

impl ZeroInitialization for StringHash {
    fn zero_init() -> Self {
        Self
    }
}

impl ZeroInitializationUnsafe for StringHash {
    unsafe fn zero_init() -> Self {
        Self
    }
}

crate::constructor::impl_trivial_copy_move!(StringHash);

impl StringHash {
    pub fn hash<T: CChar>(string: &impl StringChars<T>) -> usize {
        const MUL: u64 = 0xc6a4a7935bd1e995;
        let mix = |value: u64| value ^ (value >> 47);
        let word = |bytes: &[T]| {
            bytes
                .iter()
                .rev()
                .fold(0u64, |word, byte| (word << 8) | u64::from(byte.to_byte()))
        };

        let chars = string.chars();
        let mut hash = 0xc70f6907 ^ (chars.len() as u64).wrapping_mul(MUL);
        let (words, rest) = chars.as_chunks::<8>();
        for chunk in words {
            hash ^= mix(word(chunk).wrapping_mul(MUL)).wrapping_mul(MUL);
            hash = hash.wrapping_mul(MUL);
        }
        if !rest.is_empty() {
            hash ^= word(rest);
            hash = hash.wrapping_mul(MUL);
        }
        mix(mix(hash).wrapping_mul(MUL)) as usize
    }
}
