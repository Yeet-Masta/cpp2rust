// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::marker::PhantomData;

use crate::constructor::impl_trivial_copy_move;
use crate::initialization::{ZeroInitialization, ZeroInitializationUnsafe};
use crate::reinterpret::ByteRepr;
use crate::{ConstPtr, Ptr};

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

impl<T: 'static> ByteRepr for Tag<T> {
    const IS_OBJECT: bool = true;
}

// The tags of the library, like std::piecewise_construct, are also bound to
// references.
impl<T: 'static> From<Tag<T>> for ConstPtr<Tag<T>> {
    fn from(tag: Tag<T>) -> Self {
        Ptr::alloc(tag).into()
    }
}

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
