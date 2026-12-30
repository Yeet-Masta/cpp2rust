// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::marker::PhantomData;

use crate::constructor::impl_trivial_copy_move;
use crate::initialization::{ZeroInitialization, ZeroInitializationUnsafe};
use crate::reinterpret::ByteRepr;

// An empty class of the library that selects a function, like std::in_place_t.
pub struct Tag<T = ()>(PhantomData<T>);

impl<T> Tag<T> {
    pub fn new() -> Self {
        Tag(PhantomData)
    }
}

impl<T> Clone for Tag<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Tag<T> {}

impl<T> Default for Tag<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: 'static> ByteRepr for Tag<T> {}

impl<T> ZeroInitialization for Tag<T> {
    fn zero_init() -> Self {
        Self::new()
    }
}

impl<T> ZeroInitializationUnsafe for Tag<T> {
    unsafe fn zero_init() -> Self {
        Self::new()
    }
}

impl_trivial_copy_move!(<T> Tag<T>);
