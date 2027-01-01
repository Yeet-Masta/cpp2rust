// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The vectors of GNU C and of Clang, which are declared with the attributes
// vector_size and ext_vector_type.

use std::any::{Any, TypeId};
use std::mem::{ManuallyDrop, MaybeUninit};
use std::ops::{
    Add, AddAssign, BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Div, DivAssign,
    Index, IndexMut, Mul, MulAssign, Neg, Not, Rem, RemAssign, Shl, ShlAssign, Shr, ShrAssign, Sub,
    SubAssign,
};

use crate::complex::CastFrom;
use crate::fn_ptr_arg::{ArgRepr, FnPtrArg, record_from_repr};
use crate::reinterpret::ByteRepr;

/// The alignment of a vector, the size of which is a multiple of it.
pub trait Alignment: Copy + Default + std::fmt::Debug + 'static {}

macro_rules! alignments {
    ($($name:ident $align:literal),*) => { $(
        #[repr(align($align))]
        #[derive(Clone, Copy, Debug, Default)]
        pub struct $name;
        impl Alignment for $name {}
    )* };
}
alignments!(
    Align1 1, Align2 2, Align4 4, Align8 8, Align16 16, Align32 32, Align64 64, Align128 128,
    Align256 256, Align512 512, Align1024 1024, Align2048 2048, Align4096 4096
);

/// The storage of a variable whose initializer gives elements to the flexible
/// array member of its type. `SIZE` is that of both.
#[repr(C)]
pub union WithFlexibleArray<T, const SIZE: usize> {
    pub value: ManuallyDrop<T>,
    bytes: [MaybeUninit<u8>; SIZE],
}

impl<T, const SIZE: usize> WithFlexibleArray<T, SIZE> {
    pub fn new(value: T) -> Self {
        let mut storage = Self {
            bytes: [MaybeUninit::new(0); SIZE],
        };
        storage.value = ManuallyDrop::new(value);
        storage
    }

    /// Writes the elements of the array, which is at `offset`.
    ///
    /// # Safety
    /// Any bytes must be valid elements.
    pub unsafe fn write<U>(&mut self, offset: usize, elements: U) {
        assert!(offset + size_of::<U>() <= size_of::<Self>());
        let bytes = (&raw mut *self).cast::<u8>();
        // SAFETY: the elements are in the storage.
        unsafe { bytes.add(offset).cast::<U>().write_unaligned(elements) };
    }
}

/// The storage of a variable with an alignment of its own, as by `alignas`.
#[repr(C)]
pub struct Aligned<T, A: Alignment> {
    alignment: [A; 0],
    pub value: T,
}

impl<T, A: Alignment> Aligned<T, A> {
    #[inline]
    pub const fn new(value: T) -> Self {
        let alignment = [];
        Self { alignment, value }
    }
}

/// The type of the elements of a vector.
///
/// # Safety
/// Any bytes must be a valid value, and it must have no padding.
pub unsafe trait Lane: ByteRepr + Copy + Default + PartialOrd + std::fmt::Debug {
    /// The type of the elements of the result of a comparison.
    type Mask: Lane;
    fn mask(value: bool) -> Self::Mask;
    fn add(self, other: Self) -> Self;
    fn sub(self, other: Self) -> Self;
    fn mul(self, other: Self) -> Self;
    fn div(self, other: Self) -> Self;
    fn neg(self) -> Self;
    fn one() -> Self;
}

pub trait IntegerLane: Lane {
    fn rem(self, other: Self) -> Self;
    fn and(self, other: Self) -> Self;
    fn or(self, other: Self) -> Self;
    fn xor(self, other: Self) -> Self;
    fn shl(self, count: Self) -> Self;
    fn shr(self, count: Self) -> Self;
    fn not(self) -> Self;
}

macro_rules! impl_integer_lane {
    ($($ty:ident $mask:ident),*) => { $(
        unsafe impl Lane for $ty {
            type Mask = $mask;
            #[inline]
            fn mask(value: bool) -> $mask {
                -(value as $mask)
            }
            #[inline]
            fn add(self, other: Self) -> Self {
                self.wrapping_add(other)
            }
            #[inline]
            fn sub(self, other: Self) -> Self {
                self.wrapping_sub(other)
            }
            #[inline]
            fn mul(self, other: Self) -> Self {
                self.wrapping_mul(other)
            }
            #[inline]
            fn div(self, other: Self) -> Self {
                self.wrapping_div(other)
            }
            #[inline]
            fn neg(self) -> Self {
                self.wrapping_neg()
            }
            #[inline]
            fn one() -> Self {
                1
            }
        }
        impl IntegerLane for $ty {
            #[inline]
            fn rem(self, other: Self) -> Self {
                self.wrapping_rem(other)
            }
            #[inline]
            fn and(self, other: Self) -> Self {
                self & other
            }
            #[inline]
            fn or(self, other: Self) -> Self {
                self | other
            }
            #[inline]
            fn xor(self, other: Self) -> Self {
                self ^ other
            }
            #[inline]
            fn shl(self, count: Self) -> Self {
                self.wrapping_shl(count as u32)
            }
            #[inline]
            fn shr(self, count: Self) -> Self {
                self.wrapping_shr(count as u32)
            }
            #[inline]
            fn not(self) -> Self {
                !self
            }
        }
    )* };
}
impl_integer_lane!(
    i8 i8, i16 i16, i32 i32, i64 i64, i128 i128, isize isize, u8 i8, u16 i16, u32 i32, u64 i64,
    u128 i128, usize isize
);

macro_rules! impl_float_lane {
    ($($ty:ident $mask:ident),*) => { $(
        unsafe impl Lane for $ty {
            type Mask = $mask;
            #[inline]
            fn mask(value: bool) -> $mask {
                -(value as $mask)
            }
            #[inline]
            fn add(self, other: Self) -> Self {
                self + other
            }
            #[inline]
            fn sub(self, other: Self) -> Self {
                self - other
            }
            #[inline]
            fn mul(self, other: Self) -> Self {
                self * other
            }
            #[inline]
            fn div(self, other: Self) -> Self {
                self / other
            }
            #[inline]
            fn neg(self) -> Self {
                -self
            }
            #[inline]
            fn one() -> Self {
                1.0
            }
        }
    )* };
}
impl_float_lane!(f32 i32, f64 i64);

macro_rules! impl_cast_from {
    ($($to:ident),*) => { $(
        impl_cast_from!(@from $to: i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64);
    )* };
    (@from $to:ident: $($from:ident),*) => { $(
        impl CastFrom<$from> for $to {
            #[inline]
            fn cast_from(value: $from) -> Self {
                value as $to
            }
        }
    )* };
}
impl_cast_from!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64
);

/// The elements of a vector, an array.
pub trait Lanes: Copy + std::fmt::Debug + 'static {
    fn zero() -> Self;
}

impl<T: Lane, const N: usize> Lanes for [T; N] {
    #[inline]
    fn zero() -> Self {
        [T::default(); N]
    }
}

/// A vector with the elements of an array and the alignment of A.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Vector<L, A> {
    align: [A; 0],
    pub lanes: L,
}

impl<T: Lane, const N: usize, A: Alignment> Vector<[T; N], A> {
    #[inline]
    pub const fn new(lanes: [T; N]) -> Self {
        Vector { align: [], lanes }
    }

    #[inline]
    pub const fn splat(value: T) -> Self {
        Self::new([value; N])
    }

    /// The first elements, and zeros for the others.
    #[inline]
    pub fn from_first<const M: usize>(first: [T; M]) -> Self {
        Self::new(std::array::from_fn(|i| {
            first.get(i).copied().unwrap_or_default()
        }))
    }

    #[inline]
    pub fn lanes(&self) -> &[T; N] {
        &self.lanes
    }

    #[inline]
    pub fn map(self, f: impl Fn(T) -> T) -> Self {
        Self::new(self.lanes.map(f))
    }

    #[inline]
    fn zip<R: Lane>(self, other: Self, f: impl Fn(T, T) -> R) -> Vector<[R; N], A> {
        Vector::new(std::array::from_fn(|i| f(self.lanes[i], other.lanes[i])))
    }

    /// Each element of the other vector, converted to that of this type.
    #[inline]
    pub fn convert_from<F: Lane, B: Alignment>(other: Vector<[F; N], B>) -> Self
    where
        T: CastFrom<F>,
    {
        Self::new(other.lanes.map(T::cast_from))
    }

    /// The elements of a, or after them those of b, with the indices.
    #[inline]
    pub fn shuffle<const M: usize, B: Alignment>(
        a: Vector<[T; M], B>,
        b: Vector<[T; M], B>,
        indices: [usize; N],
    ) -> Self {
        Self::new(indices.map(|i| if i < M { a.lanes[i] } else { b.lanes[i - M] }))
    }

    #[inline]
    pub fn pick<const M: usize, B: Alignment>(a: Vector<[T; M], B>, indices: [usize; N]) -> Self {
        Self::new(indices.map(|i| a.lanes[i]))
    }

    /// Assigns the elements with the indices.
    #[inline]
    pub fn put<const M: usize, B: Alignment>(
        &mut self,
        indices: [usize; M],
        from: Vector<[T; M], B>,
    ) {
        for (index, lane) in indices.into_iter().zip(from.lanes) {
            self.lanes[index] = lane;
        }
    }

    /// Those of other, if the element of this mask isn't zero, or else of rest.
    #[inline]
    pub fn select<U: Lane, B: Alignment>(
        self,
        other: Vector<[U; N], B>,
        rest: Vector<[U; N], B>,
    ) -> Vector<[U; N], B> {
        Vector::new(std::array::from_fn(|i| {
            if self.lanes[i] != T::default() {
                other.lanes[i]
            } else {
                rest.lanes[i]
            }
        }))
    }

    #[inline]
    pub fn lanes_eq(self, other: Self) -> Vector<[T::Mask; N], A> {
        self.zip(other, |a, b| T::mask(a == b))
    }

    #[inline]
    pub fn lanes_ne(self, other: Self) -> Vector<[T::Mask; N], A> {
        self.zip(other, |a, b| T::mask(a != b))
    }

    #[inline]
    pub fn lanes_lt(self, other: Self) -> Vector<[T::Mask; N], A> {
        self.zip(other, |a, b| T::mask(a < b))
    }

    #[inline]
    pub fn lanes_le(self, other: Self) -> Vector<[T::Mask; N], A> {
        self.zip(other, |a, b| T::mask(a <= b))
    }

    #[inline]
    pub fn lanes_gt(self, other: Self) -> Vector<[T::Mask; N], A> {
        self.zip(other, |a, b| T::mask(a > b))
    }

    #[inline]
    pub fn lanes_ge(self, other: Self) -> Vector<[T::Mask; N], A> {
        self.zip(other, |a, b| T::mask(a >= b))
    }
}

impl<L: Lanes, A: Alignment> Default for Vector<L, A> {
    #[inline]
    fn default() -> Self {
        Vector {
            align: [],
            lanes: L::zero(),
        }
    }
}

crate::constructor::impl_trivial_copy_move!(<L: Lanes, A: Alignment> Vector<L, A>);
crate::constructor::impl_trivially_default_constructible!(<L: Lanes, A: Alignment> Vector<L, A>);

impl<L: Lanes, A: Alignment> crate::ZeroInitialization for Vector<L, A> {
    fn zero_init() -> Self {
        Self::default()
    }
}

impl<L: Lanes, A: Alignment> crate::ZeroInitializationUnsafe for Vector<L, A> {
    unsafe fn zero_init() -> Self {
        Self::default()
    }
}

impl<T: Lane, const N: usize, A: Alignment> Vector<[T; N], A> {
    /// The results of `f` for the elements with the same index of each vector.
    #[inline]
    pub fn each<const K: usize>(vectors: [Self; K], f: impl Fn([T; K]) -> T) -> Self {
        Self::new(std::array::from_fn(|i| f(vectors.map(|v| v.lanes[i]))))
    }
}

/// Calls `f` like `Vector::each`, for scalars.
#[inline]
pub fn apply<T, const K: usize>(values: [T; K], f: impl Fn([T; K]) -> T) -> T {
    f(values)
}

// The place of an element is found in the slice of them.
impl<T, const N: usize, A> std::ops::Deref for Vector<[T; N], A> {
    type Target = [T];
    #[inline]
    fn deref(&self) -> &[T] {
        &self.lanes
    }
}

impl<T, const N: usize, A> std::ops::DerefMut for Vector<[T; N], A> {
    #[inline]
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.lanes
    }
}

impl<T, const N: usize, A> Index<usize> for Vector<[T; N], A> {
    type Output = T;
    #[inline]
    fn index(&self, index: usize) -> &T {
        &self.lanes[index]
    }
}

impl<T, const N: usize, A> IndexMut<usize> for Vector<[T; N], A> {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut T {
        &mut self.lanes[index]
    }
}

macro_rules! impl_operator {
    ($bound:ident: $($trait:ident $name:ident $assign_trait:ident $assign:ident),*) => { $(
        impl<T: $bound, const N: usize, A: Alignment> $trait for Vector<[T; N], A> {
            type Output = Self;
            #[inline]
            fn $name(self, other: Self) -> Self {
                self.zip(other, T::$name)
            }
        }
        impl<T: $bound, const N: usize, A: Alignment> $assign_trait for Vector<[T; N], A> {
            #[inline]
            fn $assign(&mut self, other: Self) {
                *self = self.zip(other, T::$name);
            }
        }
    )* };
}
impl_operator!(
    Lane: Add add AddAssign add_assign,
    Sub sub SubAssign sub_assign,
    Mul mul MulAssign mul_assign,
    Div div DivAssign div_assign
);

macro_rules! impl_integer_operator {
    ($($trait:ident $name:ident $lane:ident $assign_trait:ident $assign:ident),*) => { $(
        impl<T: IntegerLane, const N: usize, A: Alignment> $trait for Vector<[T; N], A> {
            type Output = Self;
            #[inline]
            fn $name(self, other: Self) -> Self {
                self.zip(other, T::$lane)
            }
        }
        impl<T: IntegerLane, const N: usize, A: Alignment> $assign_trait for Vector<[T; N], A> {
            #[inline]
            fn $assign(&mut self, other: Self) {
                *self = self.zip(other, T::$lane);
            }
        }
    )* };
}
impl_integer_operator!(
    Rem rem rem RemAssign rem_assign,
    BitAnd bitand and BitAndAssign bitand_assign,
    BitOr bitor or BitOrAssign bitor_assign,
    BitXor bitxor xor BitXorAssign bitxor_assign,
    Shl shl shl ShlAssign shl_assign,
    Shr shr shr ShrAssign shr_assign
);

impl<T: Lane, const N: usize, A: Alignment> Neg for Vector<[T; N], A> {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        self.map(T::neg)
    }
}

impl<T: IntegerLane, const N: usize, A: Alignment> Not for Vector<[T; N], A> {
    type Output = Self;
    #[inline]
    fn not(self) -> Self {
        self.map(T::not)
    }
}

impl<T: Lane, const N: usize, A: Alignment> crate::PrefixInc for Vector<[T; N], A> {
    #[inline]
    fn prefix_inc(&mut self) -> &mut Self {
        *self += Self::splat(T::one());
        self
    }
}

impl<T: Lane, const N: usize, A: Alignment> crate::PrefixDec for Vector<[T; N], A> {
    #[inline]
    fn prefix_dec(&mut self) -> &mut Self {
        *self -= Self::splat(T::one());
        self
    }
}

impl<T: Lane, const N: usize, A: Alignment> crate::PostfixInc for Vector<[T; N], A> {
    #[inline]
    fn postfix_inc(&mut self) -> Self {
        let copy = *self;
        *self += Self::splat(T::one());
        copy
    }
}

impl<T: Lane, const N: usize, A: Alignment> crate::PostfixDec for Vector<[T; N], A> {
    #[inline]
    fn postfix_dec(&mut self) -> Self {
        let copy = *self;
        *self -= Self::splat(T::one());
        copy
    }
}

/// A type whose values can be seen as those of another of the same size.
///
/// # Safety
/// Any bytes must be a valid value. The padding of a vector is only at its end.
pub unsafe trait PlainBits: Copy + Default {}

macro_rules! impl_plain_bits {
    ($($ty:ident),*) => { $(unsafe impl PlainBits for $ty {})* };
}
impl_plain_bits!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64
);
unsafe impl<T: Lane, const N: usize, A: Alignment> PlainBits for Vector<[T; N], A> {}

/// The value of another type that has the same bytes.
#[inline]
pub fn bit_cast<F: PlainBits, T: PlainBits>(value: F) -> T {
    let mut result = T::default();
    let size = size_of::<F>().min(size_of::<T>());
    // SAFETY: any bytes are a valid T, and both have that size.
    unsafe {
        std::ptr::copy_nonoverlapping(
            (&raw const value).cast::<u8>(),
            (&raw mut result).cast::<u8>(),
            size,
        );
    }
    result
}

impl<T: Lane, const N: usize, A: Alignment> ByteRepr for Vector<[T; N], A> {
    fn locate(&self, offset: usize, ty: TypeId) -> Option<&dyn Any> {
        if offset == 0 && ty == TypeId::of::<Self>() {
            return Some(self);
        }
        if ty != TypeId::of::<T>() || !offset.is_multiple_of(size_of::<T>()) {
            return None;
        }
        self.lanes
            .get(offset / size_of::<T>())
            .map(|lane| lane as &dyn Any)
    }

    fn locate_mut(&mut self, offset: usize, ty: TypeId) -> Option<&mut dyn Any> {
        if offset == 0 && ty == TypeId::of::<Self>() {
            return Some(self);
        }
        if ty != TypeId::of::<T>() || !offset.is_multiple_of(size_of::<T>()) {
            return None;
        }
        self.lanes
            .get_mut(offset / size_of::<T>())
            .map(|lane| lane as &mut dyn Any)
    }

    fn len_at(&self, _offset: usize) -> Option<usize> {
        None
    }

    fn byte_size() -> usize {
        size_of::<Self>()
    }
    fn byte_align() -> usize {
        align_of::<Self>()
    }
    fn to_bytes(&self, buf: &mut [u8]) {
        for (lane, bytes) in self.lanes.iter().zip(buf.chunks_exact_mut(size_of::<T>())) {
            lane.to_bytes(bytes);
        }
    }
    fn from_bytes(buf: &[u8]) -> Self {
        let mut result = Self::default();
        for (lane, bytes) in result
            .lanes
            .iter_mut()
            .zip(buf.chunks_exact(size_of::<T>()))
        {
            *lane = T::from_bytes(bytes);
        }
        result
    }
    fn cloned(values: &[Self]) -> Option<Vec<Self>> {
        Some(values.to_vec())
    }
}

impl<T: Lane, const N: usize, A: Alignment> FnPtrArg for Vector<[T; N], A> {
    fn to_repr(self) -> ArgRepr {
        ArgRepr::Record(Box::new(self))
    }
    fn from_repr(repr: ArgRepr) -> Self {
        record_from_repr(repr)
    }
}

impl<T: Lane, const N: usize, A: Alignment> crate::Record for Vector<[T; N], A> {
    type Fields = ();
    const FIELDS: Self::Fields = ();
}
