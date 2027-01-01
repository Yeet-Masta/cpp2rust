// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The objects of empty classes in the unsafe model. Such an object has a byte,
// but as a base it shares it with the other members of the object that it is
// in, as in C++. So no one writes it.

use std::marker::PhantomData;
use std::mem::MaybeUninit;

use crate::{
    Const, ConstructorUnsafe, CopyAssignableUnsafe, DestructibleUnsafe, LvalueRefUnsafe,
    MoveAssignableUnsafe, RvalueRefUnsafe, TriviallyDestructibleUnsafe, ZeroInitializationUnsafe,
};

// The byte of an empty object, which has no value.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct EmptyObject(MaybeUninit<u8>);

impl EmptyObject {
    pub const fn new() -> Self {
        EmptyObject(MaybeUninit::uninit())
    }
}

// The place of a base T that is an empty class.
#[repr(transparent)]
pub struct EmptyBase<T>(PhantomData<T>);

impl<T> EmptyBase<T> {
    pub const fn new(value: T) -> Self {
        std::mem::forget(value);
        EmptyBase(PhantomData)
    }
}

impl<T> Clone for EmptyBase<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for EmptyBase<T> {}

impl<T> EmptyBase<T> {
    fn object(this: *const Self) -> *mut T {
        this.cast::<T>().cast_mut()
    }
}

impl Default for EmptyObject {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Default> Default for EmptyBase<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl ZeroInitializationUnsafe for EmptyObject {
    unsafe fn zero_init() -> Self {
        Self::new()
    }
}

impl<T> ZeroInitializationUnsafe for EmptyBase<T> {
    unsafe fn zero_init() -> Self {
        EmptyBase(PhantomData)
    }
}

impl DestructibleUnsafe for EmptyObject {
    unsafe fn destroy(_this: LvalueRefUnsafe<Self>) {}
}

impl<T: DestructibleUnsafe> DestructibleUnsafe for EmptyBase<T> {
    unsafe fn destroy(this: LvalueRefUnsafe<Self>) {
        unsafe { T::destroy(LvalueRefUnsafe::bind(Self::object(this.as_ptr()))) }
    }
}

impl TriviallyDestructibleUnsafe for EmptyObject {}

impl<T: TriviallyDestructibleUnsafe> TriviallyDestructibleUnsafe for EmptyBase<T> {}

macro_rules! impl_copy_or_move {
    ($source:ident, $arg:ty, $arg_t:ty, $assignable:ident, $assign:ident) => {
        impl ConstructorUnsafe<($source<$arg>,)> for EmptyObject {
            unsafe fn construct(_this: *mut Self, _: ($source<$arg>,)) {}
        }

        impl<T: ConstructorUnsafe<($source<$arg_t>,)>> ConstructorUnsafe<($source<$arg>,)>
            for EmptyBase<T>
        {
            unsafe fn construct(this: *mut Self, (src,): ($source<$arg>,)) {
                let src = Self::object(src.as_ptr().cast());
                unsafe { T::construct(Self::object(this), ($source::bind(src),)) }
            }
        }

        impl $assignable for EmptyObject {
            unsafe fn $assign(
                this: LvalueRefUnsafe<Self>,
                _src: $source<$arg>,
            ) -> LvalueRefUnsafe<Self> {
                this
            }
        }

        impl<T: $assignable> $assignable for EmptyBase<T> {
            unsafe fn $assign(
                this: LvalueRefUnsafe<Self>,
                src: $source<$arg>,
            ) -> LvalueRefUnsafe<Self> {
                let object = Self::object(this.as_ptr());
                let src = Self::object(src.as_ptr().cast());
                unsafe { T::$assign(LvalueRefUnsafe::bind(object), $source::bind(src)) };
                this
            }
        }
    };
}

impl_copy_or_move!(
    LvalueRefUnsafe,
    Const<Self>,
    Const<T>,
    CopyAssignableUnsafe,
    copy_assign
);
impl_copy_or_move!(RvalueRefUnsafe, Self, T, MoveAssignableUnsafe, move_assign);
