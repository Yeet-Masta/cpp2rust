// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![allow(private_bounds)]

use std::any::TypeId;

use crate::Record;
use crate::fn_ptr::{FnPtr, FnSig};
use crate::fn_ptr_arg::{ArgRepr, FnPtrArg, record_from_repr};
use crate::initialization::{ZeroInitialization, ZeroInitializationUnsafe};
use crate::rc::Ptr;
use crate::reference::{LvalueRefUnsafe, RvalueRefUnsafe};
use crate::reinterpret::ByteRepr;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DataMemberPointer(isize);

impl DataMemberPointer {
    #[inline]
    pub const fn null() -> Self {
        DataMemberPointer(-1)
    }

    #[inline]
    pub const fn from_offset(offset: isize) -> Self {
        DataMemberPointer(offset)
    }

    #[inline]
    pub fn is_null(self) -> bool {
        self.0 == -1
    }

    // The pointer to the same member in a class whose object is at another
    // offset from that of this one.
    #[inline]
    pub fn convert(self, offset: isize) -> Self {
        if self.is_null() {
            return self;
        }
        DataMemberPointer(self.0 + offset)
    }

    #[inline]
    pub fn offset(self) -> isize {
        if self.is_null() {
            panic!("ub: null member pointer");
        }
        self.0
    }
}

impl ByteRepr for DataMemberPointer {
    #[inline]
    fn byte_size() -> usize {
        std::mem::size_of::<isize>()
    }
    #[inline]
    fn to_bytes(&self, buf: &mut [u8]) {
        buf.copy_from_slice(&self.0.to_ne_bytes());
    }
    #[inline]
    fn from_bytes(buf: &[u8]) -> Self {
        let mut a = [0u8; std::mem::size_of::<isize>()];
        a.copy_from_slice(buf);
        DataMemberPointer(isize::from_ne_bytes(a))
    }
}

impl ZeroInitialization for DataMemberPointer {
    #[inline]
    fn zero_init() -> Self {
        Self::null()
    }
}

impl ZeroInitializationUnsafe for DataMemberPointer {
    #[inline]
    unsafe fn zero_init() -> Self {
        Self::null()
    }
}

impl FnPtrArg for DataMemberPointer {
    #[inline]
    fn to_repr(self) -> ArgRepr {
        self.0.to_repr()
    }
    #[inline]
    fn from_repr(r: ArgRepr) -> Self {
        DataMemberPointer(isize::from_repr(r))
    }
}

// The functions that pointers to member functions have in each model.
pub trait FunctionValue: Clone + PartialEq + Default + 'static {
    // The address of the function of a member at the offset, and back.
    fn to_address(&self, _offset: isize) -> usize {
        panic!("only the safe model converts function pointers to bytes");
    }
    fn from_address(_address: usize, _offset: isize) -> Self {
        panic!("only the safe model converts function pointers from bytes");
    }
}

impl<T: FnSig> FunctionValue for FnPtr<T> {
    fn to_address(&self, offset: isize) -> usize {
        self.save(offset)
    }
    fn from_address(address: usize, offset: isize) -> Self {
        FnPtr::from_address(address, offset)
    }
}

impl<T: Copy + PartialEq + 'static> FunctionValue for Option<T> {}

// A pointer to a member function has the function, which takes the object as
// its first argument, and the offset of the object that it takes in those of
// the class of the pointer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberFunctionPointer<F> {
    pub(crate) function: F,
    pub(crate) offset: isize,
}

impl<F: FunctionValue> MemberFunctionPointer<F> {
    #[inline]
    pub fn new(function: F) -> Self {
        Self::at_offset(function, 0)
    }

    #[inline]
    pub(crate) fn at_offset(function: F, offset: isize) -> Self {
        MemberFunctionPointer { function, offset }
    }

    #[inline]
    pub fn null() -> Self {
        Self::new(F::default())
    }

    #[inline]
    pub fn is_null(&self) -> bool {
        self.function == F::default()
    }
}

impl<T: Copy + PartialEq + 'static> MemberFunctionPointer<Option<T>> {
    // The pointer to the same member in another class, whose objects have those
    // of this one at `offset`.
    /// # Safety
    /// T and U are pointers to functions.
    #[inline]
    pub unsafe fn convert<U: Copy + PartialEq + 'static>(
        &self,
        offset: isize,
    ) -> MemberFunctionPointer<Option<U>> {
        const { assert!(size_of::<T>() == size_of::<U>()) };
        MemberFunctionPointer {
            function: self
                .function
                .map(|function| unsafe { std::mem::transmute_copy::<T, U>(&function) }),
            offset: self.offset + offset,
        }
    }
}

impl<T: FnSig> MemberFunctionPointer<FnPtr<T>> {
    pub fn cast<U: FnSig>(&self) -> MemberFunctionPointer<FnPtr<U>> {
        MemberFunctionPointer {
            function: self.function.cast::<U>(),
            offset: self.offset,
        }
    }
}

// The object parameter of a member function in the unsafe model.
pub trait ObjectParameter {
    /// # Safety
    /// The object has one at the offset.
    unsafe fn at_offset(self, offset: isize) -> Self;
}

impl<T> ObjectParameter for LvalueRefUnsafe<T> {
    #[inline]
    unsafe fn at_offset(self, offset: isize) -> Self {
        unsafe { self.byte_offset(offset) }
    }
}

impl<T> ObjectParameter for RvalueRefUnsafe<T> {
    #[inline]
    unsafe fn at_offset(self, offset: isize) -> Self {
        unsafe { self.byte_offset(offset) }
    }
}

impl<F: FunctionValue> Default for MemberFunctionPointer<F> {
    fn default() -> Self {
        Self::null()
    }
}

impl<F: FunctionValue> PartialEq for MemberFunctionPointer<F> {
    fn eq(&self, other: &Self) -> bool {
        self.function == other.function && (self.offset == other.offset || self.is_null())
    }
}

impl<F: FunctionValue> Eq for MemberFunctionPointer<F> {}

impl<F: FunctionValue> ByteRepr for MemberFunctionPointer<F> {
    #[inline]
    fn byte_size() -> usize {
        2 * std::mem::size_of::<isize>()
    }
    fn to_bytes(&self, buf: &mut [u8]) {
        let (function, offset) = buf.split_at_mut(std::mem::size_of::<usize>());
        self.function.to_address(self.offset).to_bytes(function);
        self.offset.to_bytes(offset);
    }
    fn from_bytes(buf: &[u8]) -> Self {
        let (function, offset) = buf.split_at(std::mem::size_of::<usize>());
        let offset = isize::from_bytes(offset);
        Self::at_offset(F::from_address(usize::from_bytes(function), offset), offset)
    }
}

impl<F: FunctionValue> ZeroInitialization for MemberFunctionPointer<F> {
    #[inline]
    fn zero_init() -> Self {
        Self::null()
    }
}

impl<F: FunctionValue> ZeroInitializationUnsafe for MemberFunctionPointer<F> {
    #[inline]
    unsafe fn zero_init() -> Self {
        Self::null()
    }
}

impl<F: FunctionValue> FnPtrArg for MemberFunctionPointer<F> {
    #[inline]
    fn to_repr(self) -> ArgRepr {
        ArgRepr::Record(Box::new(self))
    }
    #[inline]
    fn from_repr(r: ArgRepr) -> Self {
        record_from_repr(r)
    }
}

fn member_of<C: Record, T: 'static>(object: &C, offset: usize) -> &T {
    object
        .locate(offset, TypeId::of::<T>())
        .and_then(|member| member.downcast_ref::<T>())
        .unwrap_or_else(|| panic!("ub: invalid member pointer"))
}

fn member_of_mut<C: Record, T: 'static>(object: &mut C, offset: usize) -> &mut T {
    object
        .locate_mut(offset, TypeId::of::<T>())
        .and_then(|member| member.downcast_mut::<T>())
        .unwrap_or_else(|| panic!("ub: invalid member pointer"))
}

impl<C: Record> Ptr<C> {
    #[inline]
    pub fn member<T: ByteRepr>(&self, member: DataMemberPointer) -> Ptr<T> {
        if member.is_null() {
            panic!("ub: null member pointer");
        }
        let offset = member.0 as usize;
        let has = |id| self.with(|object| object.locate(offset, id).is_some());
        if !has(TypeId::of::<T>()) && has(TypeId::of::<Box<[u8]>>()) {
            // A member of an anonymous union, which has the bytes of all.
            return self
                .field_ptr_at::<Box<[u8]>, _, _>(
                    move |object| member_of(object, offset),
                    move |object| member_of_mut(object, offset),
                    offset,
                )
                .decay()
                .reinterpret_cast::<T>();
        }
        self.field_ptr_at(
            move |object| member_of(object, offset),
            move |object| member_of_mut(object, offset),
            offset,
        )
    }
}
