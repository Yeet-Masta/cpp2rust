// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::{
    any::{Any, TypeId},
    cell::RefCell,
    marker::PhantomData,
    rc::{Rc, Weak},
};

use crate::escape;
use crate::field::Root;
use crate::raw_objects;
use crate::rc::{ElemStorage, Place, Ptr, SliceParent, SliceRoot, reclaim, upgrade};

// Where the bytes of a field of a struct are, and its lengths if it is an array.
#[derive(Clone, Copy)]
pub struct FieldBytes {
    pub offset: usize,
    pub size: usize,
    pub lens: &'static [usize],
}

pub trait ByteRepr: 'static {
    fn byte_size() -> usize
    where
        Self: Sized,
    {
        // The pointers to an object of the runtime need a size for its address.
        if Self::IS_OBJECT && !Self::VARIABLE_SIZE {
            return std::mem::size_of::<Self>().max(1);
        }
        panic!(
            "byte_size is not implemented for {}",
            std::any::type_name::<Self>()
        )
    }
    // The alignment of the type in C, where it is larger than that of malloc,
    // as that of over-aligned structs.
    fn byte_align() -> usize
    where
        Self: Sized,
    {
        1
    }
    fn to_bytes(&self, _buf: &mut [u8]) {
        panic!(
            "to_bytes is not implemented for {}",
            std::any::type_name::<Self>()
        )
    }
    fn from_bytes(_buf: &[u8]) -> Self
    where
        Self: Sized,
    {
        panic!(
            "from_bytes is not implemented for {}",
            std::any::type_name::<Self>()
        )
    }
    // Whether the values of the type have no bytes, as those of a string or of
    // a struct with one. They can't be accessed through views of bytes, but
    // may be constructed in raw memory (see raw_objects.rs).
    const IS_OBJECT: bool = false;
    // The value of an object of `size` bytes that is about to be constructed in
    // raw memory.
    fn zero_object(_size: usize) -> Self
    where
        Self: Sized,
    {
        panic!(
            "{} can't be constructed in raw memory",
            std::any::type_name::<Self>()
        )
    }
    // The value of a part of such an object, which may be one that has bytes.
    fn zero_part() -> Self
    where
        Self: Sized,
    {
        let size = Self::byte_size();
        if Self::IS_OBJECT {
            Self::zero_object(size)
        } else {
            Self::from_bytes(&vec![0; size])
        }
    }
    // The object, if it is a struct, whose fields can be pointed to.
    fn as_root(_value: Weak<RefCell<Self>>) -> Option<Weak<dyn Root>>
    where
        Self: Sized,
    {
        None
    }
    // Whether the values of the type have different sizes, as arrays (boxed
    // slices) do, which have no byte_size.
    const VARIABLE_SIZE: bool = false;
    fn value_byte_size(&self) -> usize
    where
        Self: Sized,
    {
        Self::byte_size()
    }
    // The value of an array with the lengths `lens`, which its bytes don't give
    // if its elements are arrays too.
    fn array_from_bytes(buf: &[u8], _lens: &[usize]) -> Self
    where
        Self: Sized,
    {
        Self::from_bytes(buf)
    }
    // The field at an offset of a struct that is an array.
    fn array_at(_offset: usize) -> Option<FieldBytes>
    where
        Self: Sized,
    {
        None
    }
    // Writes the bytes of a value, as from_bytes reads them, to this one,
    // keeping the lengths of its arrays.
    fn assign_bytes(&mut self, buf: &[u8])
    where
        Self: Sized,
    {
        *self = Self::from_bytes(buf);
    }
    // Reads `buf`, or writes `data`, at a byte offset of a sequence of values.
    // The numbers convert all of them at once.
    #[doc(hidden)]
    fn read_slice(slice: &[Self], byte_offset: usize, buf: &mut [u8])
    where
        Self: Sized,
    {
        slice_read_bytes(slice, byte_offset, buf);
    }
    #[doc(hidden)]
    fn write_slice(slice: &mut [Self], byte_offset: usize, data: &[u8])
    where
        Self: Sized,
    {
        slice_write_bytes(slice, byte_offset, data);
    }
    // The object of type `ty` at byte `offset` of the value: itself or, if it is
    // a struct, a field, a field of a field, and so on.
    #[inline(always)]
    fn locate(&self, offset: usize, ty: TypeId) -> Option<&dyn Any>
    where
        Self: Sized,
    {
        (offset == 0 && ty == TypeId::of::<Self>()).then_some(self as &dyn Any)
    }
    #[inline(always)]
    fn locate_mut(&mut self, offset: usize, ty: TypeId) -> Option<&mut dyn Any>
    where
        Self: Sized,
    {
        (offset == 0 && ty == TypeId::of::<Self>()).then_some(self as &mut dyn Any)
    }
    // The length of the array or vector at byte `offset` of the value, which is
    // itself, a field or a field of a field.
    #[inline(always)]
    fn len_at(&self, _offset: usize) -> Option<usize>
    where
        Self: Sized,
    {
        None
    }
    // A copy of the values made at once, for the types whose copy constructor
    // can't be told from a clone. Those of others are copied one by one.
    fn cloned(_values: &[Self]) -> Option<Vec<Self>>
    where
        Self: Sized,
    {
        None
    }
}

// The bytes of the fields of a struct are converted with these functions by
// #[derive(ByteRepr)], where `start` is the offset of the field. Those of an
// array don't tell its size.
#[doc(hidden)]
#[inline]
pub fn write_bytes<T: ByteRepr>(field: &T, buf: &mut [u8], start: usize, size: usize) {
    field.to_bytes(&mut buf[start..start + size]);
}

#[doc(hidden)]
#[inline]
pub fn assign_bytes<T: ByteRepr>(field: &mut T, buf: &[u8], start: usize, size: usize) {
    field.assign_bytes(&buf[start..start + size]);
}

#[doc(hidden)]
#[inline]
pub fn read_bytes<T: ByteRepr>(buf: &[u8], start: usize) -> T {
    T::array_from_bytes(&buf[start..start + T::byte_size()], &[])
}

#[doc(hidden)]
#[inline]
pub fn read_sized_bytes<T: ByteRepr>(buf: &[u8], start: usize, size: usize, lens: &[usize]) -> T {
    T::array_from_bytes(&buf[start..start + size], lens)
}

/// The value of another type that has the same `size` bytes, as std::bit_cast
/// gives. `lens` are the lengths of the arrays in an array.
pub fn bytes_cast<F: ByteRepr, T: ByteRepr>(value: &F, size: usize, lens: &[usize]) -> T {
    let mut buf = vec![0; size];
    value.to_bytes(&mut buf);
    T::array_from_bytes(&buf, lens)
}

macro_rules! impl_byte_repr {
    ($ty:ty) => {
        impl ByteRepr for $ty {
            #[inline]
            fn byte_size() -> usize {
                std::mem::size_of::<$ty>()
            }
            #[inline]
            fn to_bytes(&self, buf: &mut [u8]) {
                // A long double field has more bytes than its f64.
                buf[..std::mem::size_of::<$ty>()].copy_from_slice(&self.to_ne_bytes());
            }
            #[inline]
            fn from_bytes(buf: &[u8]) -> Self {
                let mut a = [0u8; std::mem::size_of::<$ty>()];
                a.copy_from_slice(&buf[..std::mem::size_of::<$ty>()]);
                <$ty>::from_ne_bytes(a)
            }
            #[inline]
            fn cloned(values: &[Self]) -> Option<Vec<Self>> {
                Some(values.to_vec())
            }
            fn read_slice(slice: &[Self], byte_offset: usize, buf: &mut [u8]) {
                const SIZE: usize = std::mem::size_of::<$ty>();
                if !byte_offset.is_multiple_of(SIZE) || !buf.len().is_multiple_of(SIZE) {
                    return slice_read_bytes(slice, byte_offset, buf);
                }
                let first = byte_offset / SIZE;
                let elems = &slice[first..first + buf.len() / SIZE];
                for (bytes, elem) in buf.chunks_exact_mut(SIZE).zip(elems) {
                    bytes.copy_from_slice(&elem.to_ne_bytes());
                }
            }
            fn write_slice(slice: &mut [Self], byte_offset: usize, data: &[u8]) {
                const SIZE: usize = std::mem::size_of::<$ty>();
                if !byte_offset.is_multiple_of(SIZE) || !data.len().is_multiple_of(SIZE) {
                    return slice_write_bytes(slice, byte_offset, data);
                }
                let first = byte_offset / SIZE;
                let elems = &mut slice[first..first + data.len() / SIZE];
                for (elem, bytes) in elems.iter_mut().zip(data.chunks_exact(SIZE)) {
                    *elem = Self::from_bytes(bytes);
                }
            }
        }
    };
}

impl_byte_repr!(u8);
impl_byte_repr!(i8);
impl_byte_repr!(u16);
impl_byte_repr!(i16);
impl_byte_repr!(u32);
impl_byte_repr!(i32);
impl_byte_repr!(u64);
impl_byte_repr!(i64);
impl_byte_repr!(u128);
impl_byte_repr!(i128);
impl_byte_repr!(usize);
impl_byte_repr!(isize);
impl_byte_repr!(f32);
impl_byte_repr!(f64);

impl ByteRepr for bool {
    #[inline]
    fn byte_size() -> usize {
        1
    }
    #[inline]
    fn to_bytes(&self, buf: &mut [u8]) {
        buf[0] = *self as u8;
    }
    #[inline]
    fn from_bytes(buf: &[u8]) -> Self {
        buf[0] != 0
    }
}

impl ByteRepr for () {}
impl<T: ByteRepr> ByteRepr for Option<T> {
    const IS_OBJECT: bool = true;

    fn zero_object(_size: usize) -> Self {
        None
    }
}
// The bytes of a Value, like a field stored in one, are those of its value.
impl<T: ByteRepr> ByteRepr for std::rc::Rc<T> {
    const IS_OBJECT: bool = T::IS_OBJECT;
    fn zero_object(size: usize) -> Self {
        Rc::new(T::zero_object(size))
    }
    #[inline]
    fn byte_size() -> usize {
        T::byte_size()
    }
    fn byte_align() -> usize {
        T::byte_align()
    }
    #[inline]
    fn to_bytes(&self, buf: &mut [u8]) {
        (**self).to_bytes(buf)
    }
    #[inline]
    fn from_bytes(buf: &[u8]) -> Self {
        Rc::new(T::from_bytes(buf))
    }
}
impl<T: ByteRepr> ByteRepr for std::cell::RefCell<T> {
    const IS_OBJECT: bool = T::IS_OBJECT;
    fn zero_object(size: usize) -> Self {
        RefCell::new(T::zero_object(size))
    }
    #[inline]
    fn byte_size() -> usize {
        T::byte_size()
    }
    fn byte_align() -> usize {
        T::byte_align()
    }
    #[inline]
    fn to_bytes(&self, buf: &mut [u8]) {
        self.borrow().to_bytes(buf)
    }
    #[inline]
    fn from_bytes(buf: &[u8]) -> Self {
        RefCell::new(T::from_bytes(buf))
    }
}
impl<T: ByteRepr> ByteRepr for Box<[T]> {
    const IS_OBJECT: bool = T::IS_OBJECT;

    #[inline(always)]
    fn len_at(&self, offset: usize) -> Option<usize> {
        (offset == 0).then_some(self.len())
    }

    fn zero_object(size: usize) -> Self {
        let elem_size = T::byte_size();
        (0..size / elem_size)
            .map(|_| T::zero_object(elem_size))
            .collect()
    }

    fn byte_align() -> usize {
        T::byte_align()
    }

    fn to_bytes(&self, buf: &mut [u8]) {
        let mut offset = 0;
        for elem in self.iter() {
            let size = elem.value_byte_size();
            elem.to_bytes(&mut buf[offset..offset + size]);
            offset += size;
        }
    }

    const VARIABLE_SIZE: bool = true;

    fn value_byte_size(&self) -> usize {
        self.iter().map(T::value_byte_size).sum()
    }

    fn assign_bytes(&mut self, buf: &[u8]) {
        let mut offset = 0;
        for elem in self.iter_mut() {
            let size = elem.value_byte_size();
            elem.assign_bytes(&buf[offset..offset + size]);
            offset += size;
        }
    }

    fn from_bytes(buf: &[u8]) -> Self {
        let elem_size = T::byte_size();
        assert_eq!(buf.len() % elem_size, 0, "ub: partial array element");
        buf.chunks(elem_size).map(T::from_bytes).collect()
    }

    fn array_from_bytes(buf: &[u8], lens: &[usize]) -> Self {
        match lens {
            [len, rows @ ..] if !rows.is_empty() && *len > 0 => buf
                .chunks((buf.len() / len).max(1))
                .map(|row| T::array_from_bytes(row, rows))
                .collect(),
            _ => Self::from_bytes(buf),
        }
    }
}
impl<T: ByteRepr> ByteRepr for Box<T> {
    const IS_OBJECT: bool = true;
}
impl<T: ByteRepr, const N: usize> ByteRepr for [T; N] {
    const IS_OBJECT: bool = T::IS_OBJECT;

    fn byte_size() -> usize {
        N * T::byte_size()
    }
    fn byte_align() -> usize {
        T::byte_align()
    }
    fn to_bytes(&self, buf: &mut [u8]) {
        let size = T::byte_size();
        for (i, elem) in self.iter().enumerate() {
            elem.to_bytes(&mut buf[i * size..(i + 1) * size]);
        }
    }
    fn from_bytes(buf: &[u8]) -> Self {
        let size = T::byte_size();
        std::array::from_fn(|i| T::from_bytes(&buf[i * size..(i + 1) * size]))
    }
    fn zero_object(size: usize) -> Self {
        std::array::from_fn(|_| T::zero_object(size / N))
    }
}
impl<T: 'static> ByteRepr for *const T {}
impl<T: 'static> ByteRepr for *mut T {}

// Runs `f` with a zeroed scratch buffer of `len` elements. Small buffers live
// on the stack so that accessing memory through a reinterpreted pointer does
// not hit the allocator.
#[inline]
pub(crate) fn with_scratch<T: Copy + Default, R>(len: usize, f: impl FnOnce(&mut [T]) -> R) -> R {
    const INLINE_LEN: usize = 64;
    if len <= INLINE_LEN {
        let mut buf = [T::default(); INLINE_LEN];
        f(&mut buf[..len])
    } else {
        f(&mut vec![T::default(); len])
    }
}

// Byte-level access to the storage of an original allocation. The
// implementations are stateless: they know the source type S, while the
// storage itself (a `RefCell<S>`, `RefCell<Vec<S>>` or `RefCell<Box<[S]>>`) is
// passed in type-erased.
pub(crate) trait AllocOps {
    // Whether the storage is of values that have no bytes.
    fn holds_objects(&self) -> bool;
    fn read_bytes(&self, cell: &dyn Any, byte_offset: usize, buf: &mut [u8]);
    fn write_bytes(&self, cell: &dyn Any, byte_offset: usize, data: &[u8]);
    fn total_byte_len(&self, cell: &dyn Any) -> usize;
    fn byte_align(&self) -> usize;
    // The type of the contents of the Value of the storage, if it is one.
    fn value_type(&self) -> Option<TypeId> {
        None
    }
    // The struct that the Value of the storage holds.
    fn as_root(&self, _value: &Weak<dyn Any>) -> Option<Weak<dyn Root>> {
        None
    }
    // The bytes that the elements of a vector can take before it is
    // reallocated, if it is not borrowed mutably. None for other storage,
    // which is never reallocated.
    fn byte_capacity(&self, _cell: &dyn Any) -> Option<usize> {
        None
    }
    // Where the elements of nested storage are, the address of their buffer
    // and its byte capacity if it is their own, and the Value that holds the
    // container. None for other storage.
    fn elem_storage(&self, _storage: &dyn Any) -> Option<ElemStorage> {
        None
    }
    fn own_buffer(&self, _storage: &dyn Any) -> Option<(usize, usize)> {
        None
    }
    // The place of the first element of nested storage.
    fn place(&self, _storage: &dyn Any) -> Place {
        unreachable!()
    }
    fn root(&self, _storage: &dyn Any) -> Option<Weak<dyn Any>> {
        None
    }
}

// Type-erased handle to the original allocation of a reinterpreted pointer.
// It is a plain weak reference plus a reference to the (stateless) operations
// for the concrete storage type. Hence, it doesn't require any heap
// allocation on its own.
// The storage of a field of a struct is the field alone, as if it was a
// separate allocation.
#[derive(Clone)]
pub struct OriginalAlloc {
    storage: Storage,
    ops: &'static dyn AllocOps,
}

#[derive(Clone)]
enum Storage {
    Alloc(Weak<dyn Any>),
    Field(Weak<dyn Root>, usize),
    Nested(Rc<dyn Any>),
}

// The storage passed to the AllocOps of a field.
struct FieldStorage {
    root: Rc<dyn Root>,
    field: usize,
}

impl OriginalAlloc {
    pub(crate) fn single<T: ByteRepr>(weak: &Weak<RefCell<T>>) -> Self {
        Self::single_in::<T>(weak.clone())
    }

    pub(crate) fn slice<T: AsSlice>(weak: &Weak<RefCell<T>>) -> Self {
        Self::slice_in::<T>(weak.clone())
    }

    // The Value `weak`, which holds a RefCell<T>.
    pub(crate) fn single_in<T: ByteRepr>(weak: Weak<dyn Any>) -> Self {
        Self {
            storage: Storage::Alloc(weak),
            ops: &SingleOps::<T>(PhantomData),
        }
    }

    pub(crate) fn slice_in<T: AsSlice>(weak: Weak<dyn Any>) -> Self {
        Self {
            storage: Storage::Alloc(weak),
            ops: &SliceOps::<T>(PhantomData),
        }
    }

    // The Value of an allocation that is a whole Value.
    pub(crate) fn value(&self) -> Option<&Weak<dyn Any>> {
        match &self.storage {
            Storage::Alloc(weak) => Some(weak),
            _ => None,
        }
    }

    // The type of the contents of the Value of the storage, if it is one.
    pub(crate) fn value_type(&self) -> Option<TypeId> {
        self.ops.value_type()
    }

    // The container of nested storage, as the parent of pointers to its
    // elements.
    pub(crate) fn nested_parent<T: 'static>(&self) -> Option<Rc<dyn SliceParent<T>>> {
        match &self.storage {
            Storage::Nested(parent) => parent.downcast_ref::<Rc<dyn SliceParent<T>>>().cloned(),
            _ => None,
        }
    }

    // What identifies the allocation of the integers of pointers into it: the
    // address of its Value, or of the buffer of a vector that is not a Value,
    // e.g., a vector field.
    pub(crate) fn key(&self) -> usize {
        match &self.storage {
            Storage::Alloc(weak) => escape::key(weak),
            _ => self.own_buffer().unwrap().0,
        }
    }

    // Whether the storage holds values that have no bytes.
    pub(crate) fn holds_objects(&self) -> bool {
        self.ops.holds_objects()
    }

    // The part of type T, e.g., a base, at byte `offset` of the struct of the
    // storage.
    pub(crate) fn part<T: ByteRepr>(&self, offset: usize) -> Option<Ptr<T>> {
        let root = self.ops.as_root(self.value()?)?;
        root.upgrade()?
            .holds(offset, TypeId::of::<T>())
            .then(|| Ptr::from_root(root.clone(), offset))
    }

    pub(crate) fn is_freed(&self) -> bool {
        self.value().unwrap().strong_count() == 0
    }

    // As is_freed, for storage that may be a part of a Value. That of a vector
    // in it isn't known to be freed.
    pub(crate) fn is_value_freed(&self) -> bool {
        match &self.storage {
            Storage::Alloc(weak) => weak.strong_count() == 0,
            Storage::Field(root, _) => root.strong_count() == 0,
            Storage::Nested(_) => false,
        }
    }

    // The address of the buffer of the elements of nested storage that are
    // in one of their own, and its byte capacity.
    pub(crate) fn own_buffer(&self) -> Option<(usize, usize)> {
        match &self.storage {
            Storage::Nested(parent) => self.ops.own_buffer(&**parent),
            _ => None,
        }
    }

    // The Value that holds nested storage.
    pub(crate) fn root(&self) -> Option<Weak<dyn Any>> {
        match &self.storage {
            Storage::Nested(parent) => self.ops.root(&**parent),
            _ => None,
        }
    }

    pub(crate) fn byte_align(&self) -> usize {
        self.ops.byte_align()
    }

    pub(crate) fn byte_capacity(&self) -> Option<usize> {
        self.with_storage(|storage| self.ops.byte_capacity(storage))
    }

    // The field of type T at byte offset `field` of `root`.
    pub(crate) fn field<T: ByteRepr>(root: &Weak<dyn Root>, field: usize) -> Self {
        Self {
            storage: Storage::Field(root.clone(), field),
            ops: &FieldOps::<T>(PhantomData),
        }
    }

    pub(crate) fn nested<T: ByteRepr>(parent: &Rc<dyn SliceParent<T>>) -> Self {
        Self {
            storage: Storage::Nested(Rc::new(Rc::clone(parent))),
            ops: &NestedOps::<T>(PhantomData),
        }
    }

    #[inline]
    fn with_storage<R>(&self, f: impl FnOnce(&dyn Any) -> R) -> R {
        match &self.storage {
            Storage::Alloc(weak) => f(&*upgrade(weak)),
            Storage::Field(root, field) => f(&FieldStorage {
                root: upgrade(root),
                field: *field,
            }),
            Storage::Nested(parent) => f(&**parent),
        }
    }

    // Where bytes past the end of nested storage are: a row of an array is
    // followed by the next one, which a copy of the whole array reaches from
    // the first element.
    fn beyond_row(&self, byte_offset: usize, len: usize) -> Option<(Self, usize)> {
        let Storage::Nested(parent) = &self.storage else {
            return None;
        };
        if byte_offset.checked_add(len)? <= self.total_byte_len() {
            return None;
        }
        match self.ops.elem_storage(&**parent) {
            Some(ElemStorage::In(alloc, start)) => Some((alloc, start.wrapping_add(byte_offset))),
            _ => None,
        }
    }

    // The raw memory of an object that was constructed there, if it is reused
    // for bytes, and the offset in it.
    fn reused_memory(&self, byte_offset: usize, writes: bool) -> Option<(Self, usize)> {
        if !self.holds_objects() {
            return None;
        }
        let (alloc, offset) = match &self.storage {
            Storage::Alloc(_) => (self.clone(), byte_offset),
            Storage::Field(root, field) => (
                root.upgrade()?.original_alloc(root.clone()),
                field.wrapping_add(byte_offset),
            ),
            Storage::Nested(_) => return None,
        };
        let Storage::Alloc(value) = &alloc.storage else {
            return None;
        };
        let (memory, start) = raw_objects::reused_memory(value, writes)?;
        Some((memory, start.wrapping_add(offset)))
    }

    // Called before the bytes that are changed are read.
    #[inline]
    pub(crate) fn start_write(&self, byte_offset: usize) {
        let _ = self.reused_memory(byte_offset, true);
    }

    #[inline]
    pub(crate) fn read_bytes(&self, byte_offset: usize, buf: &mut [u8]) {
        if let Some((memory, offset)) = self.reused_memory(byte_offset, false) {
            return memory.read_bytes(offset, buf);
        }
        if let Some((array, offset)) = self.beyond_row(byte_offset, buf.len()) {
            return array.read_bytes(offset, buf);
        }
        self.with_storage(|storage| self.ops.read_bytes(storage, byte_offset, buf));
    }

    #[inline]
    pub(crate) fn write_bytes(&self, byte_offset: usize, data: &[u8]) {
        if let Some((memory, offset)) = self.reused_memory(byte_offset, true) {
            return memory.write_bytes(offset, data);
        }
        if let Some((array, offset)) = self.beyond_row(byte_offset, data.len()) {
            return array.write_bytes(offset, data);
        }
        self.with_storage(|storage| self.ops.write_bytes(storage, byte_offset, data));
    }

    pub(crate) fn total_byte_len(&self) -> usize {
        self.with_storage(|storage| self.ops.total_byte_len(storage))
    }

    // Whether an object of `size` bytes at `byte_offset` isn't in the storage,
    // which is that of a field, or of its elements. The end of the storage has
    // no object.
    pub(crate) fn is_outside_field(&self, byte_offset: usize, size: usize) -> bool {
        let live = match &self.storage {
            Storage::Alloc(_) => false,
            Storage::Field(root, _) => root.strong_count() > 0,
            Storage::Nested(parent) => {
                matches!(self.ops.elem_storage(&**parent), Some(ElemStorage::In(..)))
            }
        };
        live && {
            let len = self.total_byte_len();
            byte_offset != len && byte_offset.checked_add(size).is_none_or(|end| end > len)
        }
    }

    // The storage that an object of `size` bytes at `byte_offset` is in, and its
    // offset there.
    #[inline(never)]
    pub(crate) fn containing(self, byte_offset: usize, size: usize) -> (Self, usize) {
        if self.is_outside_field(byte_offset, size) {
            self.in_value(byte_offset)
        } else {
            (self, byte_offset)
        }
    }

    // The Value that holds byte `offset` of the storage, and the offset of
    // the byte in it, for the integers that pointers are cast to.
    pub(crate) fn in_value(self, offset: usize) -> (Self, usize) {
        match &self.storage {
            // An object constructed in raw memory is in that memory.
            Storage::Alloc(value) => match raw_objects::memory_of(value) {
                Some((memory, start)) => (memory, start.wrapping_add(offset)),
                None => (self, offset),
            },
            Storage::Field(root, field) => (
                upgrade(root).original_alloc(root.clone()),
                field.wrapping_add(offset),
            ),
            // The elements of a vector are in an allocation of their own.
            Storage::Nested(parent) => match self.ops.elem_storage(&**parent) {
                Some(ElemStorage::In(alloc, start)) => alloc.in_value(start.wrapping_add(offset)),
                _ => (self, offset),
            },
        }
    }

    // The place of byte `offset` of the storage, which orders pointers. Unlike
    // in_value, it doesn't need the Value to be alive, unless it holds a
    // vector that the storage is in the buffer of.
    pub(crate) fn place(&self, offset: usize) -> Place {
        match &self.storage {
            Storage::Alloc(weak) => Place::in_value(weak, offset),
            Storage::Field(root, field) => Place::in_value(root, field.wrapping_add(offset)),
            Storage::Nested(parent) => self.ops.place(&**parent).offset(offset),
        }
    }

    pub(crate) fn delete(&self) {
        let Storage::Alloc(weak) = &self.storage else {
            panic!("ub: invalid delete");
        };
        drop(reclaim(weak, "ub: invalid delete"));
    }
}

// Read bytes starting at `byte_offset` from a slice of S elements into `buf`.
// Only serializes the overlapping elements, not the whole slice.
fn slice_read_bytes<S: ByteRepr>(slice: &[S], byte_offset: usize, buf: &mut [u8]) {
    if S::VARIABLE_SIZE {
        return rows_read_bytes(slice, byte_offset, buf);
    }
    read_elems(S::byte_size(), byte_offset, buf, &|idx, bytes| {
        slice[idx].to_bytes(bytes)
    });
}

// Likewise, for elements of `elem_size` bytes whose bytes `to_bytes` gives. It
// isn't generic, as this is built for each type that is pointed to.
fn read_elems(
    elem_size: usize,
    byte_offset: usize,
    buf: &mut [u8],
    to_bytes: &dyn Fn(usize, &mut [u8]),
) {
    let first_elem = byte_offset / elem_size;
    let whole = byte_offset.is_multiple_of(elem_size) && buf.len().is_multiple_of(elem_size);
    if whole {
        for (idx, bytes) in buf.chunks_exact_mut(elem_size).enumerate() {
            to_bytes(first_elem + idx, bytes);
        }
        return;
    }
    let end = byte_offset + buf.len();
    with_scratch(elem_size, |elem_buf| {
        for idx in first_elem..end.div_ceil(elem_size) {
            let elem_start = idx * elem_size;
            let (from, to) = (byte_offset.max(elem_start), end.min(elem_start + elem_size));
            to_bytes(idx, elem_buf);
            buf[from - byte_offset..to - byte_offset]
                .copy_from_slice(&elem_buf[from - elem_start..to - elem_start]);
        }
    });
}

// The bytes of rows, whose sizes differ, e.g., of a 2D array.
fn rows_read_bytes<S: ByteRepr>(rows: &[S], byte_offset: usize, buf: &mut [u8]) {
    let end = byte_offset + buf.len();
    let mut start = 0;
    for row in rows {
        let size = row.value_byte_size();
        if start < end && byte_offset < start + size {
            let mut bytes = vec![0; size];
            row.to_bytes(&mut bytes);
            let (from, to) = (byte_offset.max(start), end.min(start + size));
            buf[from - byte_offset..to - byte_offset]
                .copy_from_slice(&bytes[from - start..to - start]);
        }
        start += size;
    }
}

fn rows_write_bytes<S: ByteRepr>(rows: &mut [S], byte_offset: usize, data: &[u8]) {
    let end = byte_offset + data.len();
    let mut start = 0;
    for row in rows {
        let size = row.value_byte_size();
        if start < end && byte_offset < start + size {
            let mut bytes = vec![0; size];
            row.to_bytes(&mut bytes);
            let (from, to) = (byte_offset.max(start), end.min(start + size));
            bytes[from - start..to - start]
                .copy_from_slice(&data[from - byte_offset..to - byte_offset]);
            row.assign_bytes(&bytes);
        }
        start += size;
    }
}

// Write `data` at `byte_offset` into a slice of S elements.
// Only deserializes/reserializes the overlapping elements.
fn slice_write_bytes<S: ByteRepr>(slice: &mut [S], byte_offset: usize, data: &[u8]) {
    if S::VARIABLE_SIZE {
        return rows_write_bytes(slice, byte_offset, data);
    }
    let access = &mut |idx: usize, access: Access| match access {
        Access::Load(bytes) => slice[idx].to_bytes(bytes),
        Access::Store(bytes) => slice[idx].assign_bytes(bytes),
    };
    write_elems(S::byte_size(), byte_offset, data, access);
}

// What to do with the bytes of an element.
enum Access<'a> {
    Load(&'a mut [u8]),
    Store(&'a [u8]),
}

fn write_elems(
    elem_size: usize,
    byte_offset: usize,
    data: &[u8],
    access: &mut dyn FnMut(usize, Access),
) {
    let first_elem = byte_offset / elem_size;
    let whole = byte_offset.is_multiple_of(elem_size) && data.len().is_multiple_of(elem_size);
    if whole {
        for (idx, bytes) in data.chunks_exact(elem_size).enumerate() {
            access(first_elem + idx, Access::Store(bytes));
        }
        return;
    }
    let end = byte_offset + data.len();
    with_scratch(elem_size, |elem_buf| {
        for idx in first_elem..end.div_ceil(elem_size) {
            let elem_start = idx * elem_size;
            let (from, to) = (byte_offset.max(elem_start), end.min(elem_start + elem_size));
            let part = &data[from - byte_offset..to - byte_offset];
            if part.len() == elem_size {
                access(idx, Access::Store(part));
                continue;
            }
            access(idx, Access::Load(elem_buf));
            elem_buf[from - elem_start..to - elem_start].copy_from_slice(part);
            access(idx, Access::Store(elem_buf));
        }
    });
}

struct SingleOps<T>(PhantomData<fn() -> T>);

impl<T: ByteRepr> AllocOps for SingleOps<T> {
    fn holds_objects(&self) -> bool {
        T::IS_OBJECT
    }

    fn as_root(&self, value: &Weak<dyn Any>) -> Option<Weak<dyn Root>> {
        let value = value.upgrade()?.downcast::<RefCell<T>>().ok()?;
        T::as_root(Rc::downgrade(&value))
    }

    fn read_bytes(&self, cell: &dyn Any, byte_offset: usize, buf: &mut [u8]) {
        let cell = cell.downcast_ref::<RefCell<T>>().unwrap();
        T::read_slice(std::slice::from_ref(&*cell.borrow()), byte_offset, buf);
    }

    fn write_bytes(&self, cell: &dyn Any, byte_offset: usize, data: &[u8]) {
        let cell = cell.downcast_ref::<RefCell<T>>().unwrap();
        T::write_slice(
            std::slice::from_mut(&mut *cell.borrow_mut()),
            byte_offset,
            data,
        );
    }

    fn total_byte_len(&self, cell: &dyn Any) -> usize {
        if !T::VARIABLE_SIZE {
            return T::byte_size();
        }
        let cell = cell.downcast_ref::<RefCell<T>>().unwrap();
        cell.borrow().value_byte_size()
    }

    fn byte_align(&self) -> usize {
        T::byte_align()
    }

    fn value_type(&self) -> Option<TypeId> {
        Some(TypeId::of::<T>())
    }
}

pub(crate) trait AsSlice: 'static {
    type Elem: ByteRepr;
    // Whether the storage of the elements is reallocated as they are added.
    const RESIZABLE: bool;
    fn capacity(&self) -> usize;
    fn as_slice(&self) -> &[Self::Elem];
    fn as_slice_mut(&mut self) -> &mut [Self::Elem];
}

impl<S: ByteRepr> AsSlice for Vec<S> {
    type Elem = S;
    const RESIZABLE: bool = true;
    fn capacity(&self) -> usize {
        self.capacity()
    }
    fn as_slice(&self) -> &[S] {
        self
    }
    fn as_slice_mut(&mut self) -> &mut [S] {
        self
    }
}

impl<S: ByteRepr> AsSlice for Box<[S]> {
    type Elem = S;
    const RESIZABLE: bool = false;
    fn capacity(&self) -> usize {
        self.len()
    }
    fn as_slice(&self) -> &[S] {
        self
    }
    fn as_slice_mut(&mut self) -> &mut [S] {
        self
    }
}

struct SliceOps<T>(PhantomData<fn() -> T>);

impl<T: AsSlice> AllocOps for SliceOps<T> {
    fn holds_objects(&self) -> bool {
        <T::Elem as ByteRepr>::IS_OBJECT
    }

    fn read_bytes(&self, cell: &dyn Any, byte_offset: usize, buf: &mut [u8]) {
        let cell = cell.downcast_ref::<RefCell<T>>().unwrap();
        T::Elem::read_slice(cell.borrow().as_slice(), byte_offset, buf);
    }

    fn write_bytes(&self, cell: &dyn Any, byte_offset: usize, data: &[u8]) {
        let cell = cell.downcast_ref::<RefCell<T>>().unwrap();
        T::Elem::write_slice(cell.borrow_mut().as_slice_mut(), byte_offset, data);
    }

    fn total_byte_len(&self, cell: &dyn Any) -> usize {
        let cell = cell.downcast_ref::<RefCell<T>>().unwrap();
        elems_byte_len(cell.borrow().as_slice())
    }

    fn byte_align(&self) -> usize {
        <T::Elem as ByteRepr>::byte_align()
    }

    fn value_type(&self) -> Option<TypeId> {
        Some(TypeId::of::<T>())
    }

    fn byte_capacity(&self, cell: &dyn Any) -> Option<usize> {
        if !T::RESIZABLE {
            return None;
        }
        let cell = cell.downcast_ref::<RefCell<T>>().unwrap();
        let value = cell.try_borrow().ok()?;
        Some(capacity_bytes(value.as_slice(), value.capacity()))
    }
}

struct FieldOps<T>(PhantomData<fn() -> T>);

impl<T: ByteRepr> AllocOps for FieldOps<T> {
    fn holds_objects(&self) -> bool {
        T::IS_OBJECT
    }

    fn read_bytes(&self, storage: &dyn Any, byte_offset: usize, buf: &mut [u8]) {
        let storage = storage.downcast_ref::<FieldStorage>().unwrap();
        let field = Ptr::<T>::borrow_field(&*storage.root, storage.field);
        T::read_slice(std::slice::from_ref(&*field), byte_offset, buf);
    }

    fn write_bytes(&self, storage: &dyn Any, byte_offset: usize, data: &[u8]) {
        let storage = storage.downcast_ref::<FieldStorage>().unwrap();
        let mut field = Ptr::<T>::borrow_field_mut(&*storage.root, storage.field);
        T::write_slice(std::slice::from_mut(&mut *field), byte_offset, data);
    }

    fn total_byte_len(&self, _storage: &dyn Any) -> usize {
        T::byte_size()
    }

    fn byte_align(&self) -> usize {
        T::byte_align()
    }
}

struct NestedOps<T>(PhantomData<fn() -> T>);

impl<T: ByteRepr> AllocOps for NestedOps<T> {
    fn holds_objects(&self) -> bool {
        T::IS_OBJECT
    }

    fn read_bytes(&self, parent: &dyn Any, byte_offset: usize, buf: &mut [u8]) {
        let parent = parent.downcast_ref::<Rc<dyn SliceParent<T>>>().unwrap();
        let root = parent.root();
        T::read_slice(&parent.borrow_slice(&root), byte_offset, buf);
    }

    fn write_bytes(&self, parent: &dyn Any, byte_offset: usize, data: &[u8]) {
        let parent = parent.downcast_ref::<Rc<dyn SliceParent<T>>>().unwrap();
        let root = parent.root();
        T::write_slice(&mut parent.borrow_slice_mut(&root), byte_offset, data);
    }

    fn total_byte_len(&self, parent: &dyn Any) -> usize {
        let parent = parent.downcast_ref::<Rc<dyn SliceParent<T>>>().unwrap();
        let root = parent.root();
        elems_byte_len(&parent.borrow_slice(&root))
    }

    fn byte_align(&self) -> usize {
        T::byte_align()
    }

    fn byte_capacity(&self, parent: &dyn Any) -> Option<usize> {
        Some(self.own_buffer(parent)?.1)
    }

    fn elem_storage(&self, parent: &dyn Any) -> Option<ElemStorage> {
        let parent = parent.downcast_ref::<Rc<dyn SliceParent<T>>>().unwrap();
        Some(parent.elem_storage())
    }

    fn place(&self, parent: &dyn Any) -> Place {
        let parent = parent.downcast_ref::<Rc<dyn SliceParent<T>>>().unwrap();
        parent.place()
    }

    fn own_buffer(&self, parent: &dyn Any) -> Option<(usize, usize)> {
        let parent = parent.downcast_ref::<Rc<dyn SliceParent<T>>>().unwrap();
        let ElemStorage::Own(address, capacity) = parent.elem_storage() else {
            return None;
        };
        let root = parent.root();
        let elems = parent.borrow_slice(&root);
        Some((address, capacity_bytes(&elems, capacity)))
    }

    fn root(&self, parent: &dyn Any) -> Option<Weak<dyn Any>> {
        let parent = parent.downcast_ref::<Rc<dyn SliceParent<T>>>().unwrap();
        Some(match parent.root() {
            SliceRoot::Alloc(root) => Rc::downgrade(&root),
            SliceRoot::Field(root) => Rc::downgrade(&(root as Rc<dyn Any>)),
        })
    }
}

// The bytes of the elements, whose sizes differ if they are rows.
fn elems_byte_len<S: ByteRepr>(elems: &[S]) -> usize {
    if S::VARIABLE_SIZE {
        elems.iter().map(S::value_byte_size).sum()
    } else {
        elems.len() * S::byte_size()
    }
}

// The bytes that `capacity` elements take, which are rows as long as the
// first one if their sizes differ, as the arrays in a vector are.
fn capacity_bytes<S: ByteRepr>(elems: &[S], capacity: usize) -> usize {
    if S::VARIABLE_SIZE {
        capacity * elems.first().map_or(0, S::value_byte_size)
    } else {
        capacity * S::byte_size()
    }
}
