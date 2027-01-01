// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::ByteRepr;

/// An array with many constant elements of `size` bytes, whose numbers are in a
/// static one, so that no code has to construct each.
pub fn make_table<N: ByteRepr, T: ByteRepr>(data: &[N], size: usize) -> Box<[T]> {
    let mut bytes = vec![0; std::mem::size_of_val(data)];
    for (number, bytes) in data.iter().zip(bytes.chunks_exact_mut(N::byte_size())) {
        number.to_bytes(bytes);
    }
    bytes.chunks_exact(size).map(T::from_bytes).collect()
}
