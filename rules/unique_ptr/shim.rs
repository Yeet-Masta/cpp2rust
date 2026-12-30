// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::cell::RefCell;
use std::rc::Rc;

use crate::{
    AsPointer, AssignableFrom, AssignableFromUnsafe, ByteRepr, ConstructibleFrom,
    ConstructibleFromUnsafe, Constructor, ConstructorUnsafe, Destructible, DestructibleUnsafe,
    LvalueRef, LvalueRefUnsafe, MoveAssignable, MoveAssignableUnsafe, ObjectAccess,
    ObjectAccessUnsafe, Ptr, RvalueRef, RvalueRefUnsafe, Swappable, SwappableUnsafe, Upcast,
    UpcastUnsafe, Value, ZeroInitialization, ZeroInitializationUnsafe,
};

// A new object on the heap, constructed in place from args.
pub fn new_object<T, O, Args>(args: Args) -> Value<T>
where
    T: ConstructibleFrom<Args, O> + ZeroInitialization,
{
    let object: Value<T> = Rc::new(RefCell::new(T::zero_init()));
    T::construct_from(object.as_pointer(), args);
    object
}

/// # Safety
/// `args` refer to live objects.
pub unsafe fn new_object_unsafe<T, O, Args>(args: Args) -> Box<T>
where
    T: ConstructibleFromUnsafe<Args, O> + ZeroInitializationUnsafe,
{
    unsafe {
        let mut object = Box::new(T::zero_init());
        T::construct_from(&raw mut *object, args);
        object
    }
}

pub trait CppArray<T> {}

// std::unique_ptr<T>, which owns an object made with new.
pub struct UniquePtr<T>(Ptr<T>);

// As UniquePtr, in the unsafe model.
#[repr(transparent)]
pub struct UniquePtrUnsafe<T>(*mut T);

impl<T> UniquePtr<T> {
    #[inline]
    pub fn new(ptr: Ptr<T>) -> Self {
        Self(ptr)
    }

    #[inline]
    pub fn get(&self) -> Ptr<T> {
        self.0.clone()
    }

    #[inline]
    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }

    #[inline]
    pub fn release(&mut self) -> Ptr<T> {
        std::mem::replace(&mut self.0, Ptr::null())
    }

    #[inline]
    pub fn take(&mut self) -> Self {
        Self(self.release())
    }

    // The conversion to a pointer to a base.
    #[inline]
    pub fn take_as<B>(&mut self) -> UniquePtr<B>
    where
        T: Upcast<B>,
    {
        UniquePtr(T::upcast(self.release()))
    }
}

impl<T> ObjectAccess<UniquePtr<T>> for &mut UniquePtr<T> {
    fn with<R>(&self, f: impl FnOnce(&UniquePtr<T>) -> R) -> R {
        f(self)
    }

    fn with_mut<R>(&mut self, f: impl FnOnce(&mut UniquePtr<T>) -> R) -> R {
        f(self)
    }
}

impl<T> ObjectAccess<Option<Value<T>>> for &mut Option<Value<T>> {
    fn with<R>(&self, f: impl FnOnce(&Option<Value<T>>) -> R) -> R {
        f(self)
    }

    fn with_mut<R>(&mut self, f: impl FnOnce(&mut Option<Value<T>>) -> R) -> R {
        f(self)
    }
}

impl<T: Destructible> UniquePtr<T> {
    pub fn make<O, Args>(args: Args) -> Self
    where
        T: ConstructibleFrom<Args, O> + ZeroInitialization,
    {
        let ptr = Ptr::alloc(T::zero_init());
        T::construct_from(ptr.clone(), args);
        Self(ptr)
    }

    pub fn reset(mut this: impl ObjectAccess<Self>, ptr: Ptr<T>) {
        let old = this.with_mut(|this| std::mem::replace(&mut this.0, ptr));
        if !old.is_null() {
            T::delete_object(old);
        }
    }
}

impl<T> UniquePtrUnsafe<T> {
    #[inline]
    pub fn new(ptr: *mut T) -> Self {
        Self(ptr)
    }

    #[inline]
    pub fn get(&self) -> *mut T {
        self.0
    }

    #[inline]
    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }

    #[inline]
    pub fn release(&mut self) -> *mut T {
        std::mem::replace(&mut self.0, std::ptr::null_mut())
    }

    #[inline]
    pub fn take(&mut self) -> Self {
        Self(self.release())
    }

    /// The conversion to a pointer to a base.
    /// # Safety
    /// The pointer is null or points to a live object.
    #[inline]
    pub unsafe fn take_as<B>(&mut self) -> UniquePtrUnsafe<B>
    where
        T: UpcastUnsafe<B>,
    {
        UniquePtrUnsafe(unsafe { T::upcast(self.release()) })
    }
}

impl<T: DestructibleUnsafe> UniquePtrUnsafe<T> {
    /// # Safety
    /// `args` refer to live objects.
    pub unsafe fn make<O, Args>(args: Args) -> Self
    where
        T: ConstructibleFromUnsafe<Args, O> + ZeroInitializationUnsafe,
    {
        Self(Box::into_raw(unsafe {
            new_object_unsafe::<T, O, Args>(args)
        }))
    }

    /// # Safety
    /// `this` points to a live object, and `ptr` is null or made with new.
    pub unsafe fn reset(this: impl ObjectAccessUnsafe<Self>, ptr: *mut T) {
        unsafe {
            let old = std::mem::replace(&mut (*this.into_ptr()).0, ptr);
            if !old.is_null() {
                T::delete_object(old);
            }
        }
    }
}

impl<T: 'static> ByteRepr for UniquePtr<T> {}

macro_rules! impl_unique_ptr {
    ($ty:ident, $null:expr) => {
        impl<T> Default for $ty<T> {
            fn default() -> Self {
                Self($null)
            }
        }

        impl<T> crate::IsNothrowMoveConstructible for $ty<T> {
            type Type = crate::TrueType;
        }

        impl<T> crate::IsCopyConstructible for $ty<T> {
            type Type = crate::FalseType;
        }
    };
}

impl_unique_ptr!(UniquePtr, Ptr::null());
impl_unique_ptr!(UniquePtrUnsafe, std::ptr::null_mut());

impl<T> ZeroInitialization for UniquePtr<T> {
    fn zero_init() -> Self {
        Self::default()
    }
}

impl<T> ZeroInitializationUnsafe for UniquePtrUnsafe<T> {
    unsafe fn zero_init() -> Self {
        Self::default()
    }
}

impl<T: Destructible> Destructible for UniquePtr<T> {
    fn destroy(this: LvalueRef<Self>) {
        Self::reset(this, Ptr::null());
    }
}

impl<T: DestructibleUnsafe> DestructibleUnsafe for UniquePtrUnsafe<T> {
    unsafe fn destroy(this: LvalueRefUnsafe<Self>) {
        unsafe { Self::reset(this, std::ptr::null_mut()) }
    }
}

impl<T: 'static> Constructor<()> for UniquePtr<T> {
    fn construct(this: Ptr<Self>, _: ()) {
        this.write(Self::default());
    }
}

impl<T> ConstructorUnsafe<()> for UniquePtrUnsafe<T> {
    unsafe fn construct(this: *mut Self, _: ()) {
        unsafe { this.write(Self::default()) }
    }
}

// The construction from a pointer, as emplace_back does.
impl<T: 'static> Constructor<(Ptr<T>,)> for UniquePtr<T> {
    fn construct(this: Ptr<Self>, (ptr,): (Ptr<T>,)) {
        this.write(Self(ptr));
    }
}

impl<T> ConstructorUnsafe<(*mut T,)> for UniquePtrUnsafe<T> {
    unsafe fn construct(this: *mut Self, (ptr,): (*mut T,)) {
        unsafe { this.write(Self(ptr)) }
    }
}

impl<T: Upcast<B> + 'static, B: 'static> Constructor<(RvalueRef<UniquePtr<T>>,)> for UniquePtr<B> {
    fn construct(this: Ptr<Self>, (src,): (RvalueRef<UniquePtr<T>>,)) {
        let value = src.as_pointer().with_mut(UniquePtr::take_as);
        this.write(value);
    }
}

impl<T: UpcastUnsafe<B>, B> ConstructorUnsafe<(RvalueRefUnsafe<UniquePtrUnsafe<T>>,)>
    for UniquePtrUnsafe<B>
{
    unsafe fn construct(this: *mut Self, (src,): (RvalueRefUnsafe<UniquePtrUnsafe<T>>,)) {
        unsafe { this.write((*src.as_ptr()).take_as()) }
    }
}

impl<T: Destructible> MoveAssignable for UniquePtr<T> {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        let ptr = src.as_pointer().with_mut(Self::release);
        Self::reset(this.as_pointer(), ptr);
        this
    }
}

impl<T: DestructibleUnsafe> MoveAssignableUnsafe for UniquePtrUnsafe<T> {
    unsafe fn move_assign(
        this: LvalueRefUnsafe<Self>,
        src: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe {
            let ptr = (*src.as_ptr()).release();
            Self::reset(LvalueRefUnsafe::bind(this.as_ptr()), ptr);
        }
        this
    }
}

impl<T: Upcast<B> + 'static, B: Destructible> AssignableFrom<RvalueRef<UniquePtr<T>>>
    for UniquePtr<B>
{
    fn assign_from(this: LvalueRef<Self>, src: RvalueRef<UniquePtr<T>>) -> LvalueRef<Self> {
        let ptr = T::upcast(src.as_pointer().with_mut(UniquePtr::release));
        Self::reset(this.as_pointer(), ptr);
        this
    }
}

impl<T: UpcastUnsafe<B>, B: DestructibleUnsafe>
    AssignableFromUnsafe<RvalueRefUnsafe<UniquePtrUnsafe<T>>> for UniquePtrUnsafe<B>
{
    unsafe fn assign_from(
        this: LvalueRefUnsafe<Self>,
        src: RvalueRefUnsafe<UniquePtrUnsafe<T>>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe {
            let ptr = T::upcast((*src.as_ptr()).release());
            Self::reset(LvalueRefUnsafe::bind(this.as_ptr()), ptr);
        }
        this
    }
}

impl<T: 'static> Swappable for UniquePtr<T> {
    fn swap(this: LvalueRef<Self>, other: LvalueRef<Self>) {
        this.as_pointer()
            .swap_with(&other.as_pointer(), |p| p.with_mut(Self::take));
    }
}

impl<T> SwappableUnsafe for UniquePtrUnsafe<T> {
    unsafe fn swap(this: LvalueRefUnsafe<Self>, other: LvalueRefUnsafe<Self>) {
        unsafe { std::ptr::swap(this.as_ptr(), other.as_ptr()) }
    }
}

impl<T> crate::IsNothrowMoveConstructible for Option<Value<T>> {
    type Type = crate::TrueType;
}

impl<T> crate::IsCopyConstructible for Option<Value<T>> {
    type Type = crate::FalseType;
}

impl<T> crate::IsNothrowMoveConstructible for Option<Box<[T]>> {
    type Type = crate::TrueType;
}

impl<T> crate::IsCopyConstructible for Option<Box<[T]>> {
    type Type = crate::FalseType;
}

// Destroys the owned object.
impl<T: Destructible> Destructible for Option<Value<T>> {
    fn destroy(this: LvalueRef<Self>) {
        reset_array(this, None);
    }
}

impl<T: DestructibleUnsafe> DestructibleUnsafe for Option<Box<[T]>> {
    unsafe fn destroy(this: LvalueRefUnsafe<Self>) {
        unsafe { reset_array_unsafe(this, None) }
    }
}

// TODO: destroy the owned object; this destructor does nothing.
impl DestructibleUnsafe for Option<Box<dyn std::any::Any>> {
    unsafe fn destroy(_this: LvalueRefUnsafe<Self>) {}
}

// Replaces the array that a std::unique_ptr<T[]> owns.
pub fn reset_array<T: Destructible>(
    mut this: impl ObjectAccess<Option<Value<T>>>,
    array: Option<Value<T>>,
) {
    if let Some(old) = this.with_mut(|this| std::mem::replace(this, array)) {
        T::destroy(LvalueRef::bind(old.as_pointer()));
    }
}

/// # Safety
/// `this` points to a live object.
pub unsafe fn reset_array_unsafe<T: DestructibleUnsafe>(
    this: impl ObjectAccessUnsafe<Option<Box<[T]>>>,
    array: Option<Box<[T]>>,
) {
    unsafe {
        if let Some(mut old) = std::mem::replace(&mut *this.into_ptr(), array) {
            for elem in old.iter_mut().rev() {
                T::destroy(LvalueRefUnsafe::bind(elem));
            }
        }
    }
}

impl<T> Constructor<(RvalueRef<Self>,)> for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn construct(this: Ptr<Self>, (src,): (RvalueRef<Self>,)) {
        let value = src.as_pointer().with_mut(Option::take);
        this.with_mut(|dst| *dst = value);
    }
}

impl<T> MoveAssignable for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        let value = src.as_pointer().with_mut(Option::take);
        this.as_pointer().with_mut(|dst| *dst = value);
        this
    }
}

impl<T: ?Sized> ConstructorUnsafe<(RvalueRefUnsafe<Self>,)> for Option<Box<T>> {
    unsafe fn construct(this: *mut Self, (src,): (RvalueRefUnsafe<Self>,)) {
        let src = src.as_ptr();
        unsafe { std::ptr::write(this, (*src).take()) }
    }
}

impl<T: ?Sized> MoveAssignableUnsafe for Option<Box<T>> {
    unsafe fn move_assign(
        this: LvalueRefUnsafe<Self>,
        src: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        let src = src.as_ptr();
        unsafe { *this.as_ptr() = (*src).take() };
        this
    }
}

impl<T: ByteRepr> AssignableFrom<RvalueRef<Self>> for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn assign_from(this: LvalueRef<Self>, rhs: RvalueRef<Self>) -> LvalueRef<Self> {
        <Self as MoveAssignable>::move_assign(LvalueRef::bind(this.as_pointer()), rhs);
        this
    }
}

impl<T: ?Sized> AssignableFromUnsafe<RvalueRefUnsafe<Self>> for Option<Box<T>> {
    unsafe fn assign_from(
        this: LvalueRefUnsafe<Self>,
        rhs: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe {
            <Self as MoveAssignableUnsafe>::move_assign(LvalueRefUnsafe::bind(this.as_ptr()), rhs)
        };
        this
    }
}

impl<T> Swappable for Option<Value<T>>
where
    Self: ByteRepr,
{
    fn swap(this: LvalueRef<Self>, other: LvalueRef<Self>) {
        this.as_pointer()
            .swap_with(&other.as_pointer(), |p| p.with_mut(Option::take));
    }
}

impl<T: ?Sized> SwappableUnsafe for Option<Box<T>> {
    unsafe fn swap(this: LvalueRefUnsafe<Self>, other: LvalueRefUnsafe<Self>) {
        unsafe { std::ptr::swap(this.as_ptr(), other.as_ptr()) }
    }
}

/// The array that `ptr`, made with new[], points to.
/// # Safety
/// `ptr` is null or points to the first element of an array made with new[].
pub unsafe fn owned_array<T>(ptr: *mut T) -> Option<Box<[T]>> {
    if ptr.is_null() {
        return None;
    }
    unsafe {
        let len = crate::take_array_length(ptr);
        Some(Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)))
    }
}
