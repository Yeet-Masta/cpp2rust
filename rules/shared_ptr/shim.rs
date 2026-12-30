// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::{
    ByteRepr, Const, ConstructibleFrom, ConstructibleFromUnsafe, Constructor, ConstructorUnsafe,
    CopyAssignable, CopyAssignableUnsafe, Destructible, DestructibleUnsafe, LvalueRef,
    LvalueRefUnsafe, MoveAssignable, MoveAssignableUnsafe, ObjectAccess, ObjectAccessUnsafe,
    Polymorphic, PolymorphicUnsafe, Ptr, RvalueRef, RvalueRefUnsafe, Swappable, SwappableUnsafe,
    UniquePtr, UniquePtrUnsafe, Upcast, UpcastUnsafe, ZeroInitialization, ZeroInitializationUnsafe,
};

// What the shared and weak pointers to an object have in common.
pub struct SharedControl {
    // The number of std::shared_ptr that own the object.
    owners: Cell<i64>,
    delete: RefCell<Option<Box<dyn FnOnce()>>>,
}

// The ownership of an object by a std::shared_ptr.
struct Owner(Rc<SharedControl>);

impl Owner {
    fn new(delete: Box<dyn FnOnce()>) -> Self {
        Self(Rc::new(SharedControl {
            owners: Cell::new(1),
            delete: RefCell::new(Some(delete)),
        }))
    }

    fn share(control: &Rc<SharedControl>) -> Self {
        control.owners.set(control.owners.get() + 1);
        Self(control.clone())
    }
}

impl Clone for Owner {
    fn clone(&self) -> Self {
        Self::share(&self.0)
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        self.0.owners.set(self.0.owners.get() - 1);
        if self.0.owners.get() == 0 {
            let delete = self.0.delete.take();
            if let Some(delete) = delete {
                delete();
            }
        }
    }
}

// std::shared_ptr<T>, whose object is deleted with the last one that owns it.
pub struct SharedPtr<T> {
    ptr: Ptr<T>,
    owner: Option<Owner>,
}

// std::weak_ptr<T>.
pub struct WeakPtr<T> {
    ptr: Ptr<T>,
    control: Option<Rc<SharedControl>>,
}

impl<T> SharedPtr<T> {
    #[inline]
    pub fn get(&self) -> Ptr<T> {
        self.ptr.clone()
    }

    #[inline]
    pub fn is_null(&self) -> bool {
        self.ptr.is_null()
    }

    pub fn use_count(&self) -> i64 {
        self.owner.as_ref().map_or(0, |owner| owner.0.owners.get())
    }

    // A pointer to ptr that shares the ownership of the object.
    pub fn alias<U>(&self, ptr: Ptr<U>) -> SharedPtr<U> {
        SharedPtr {
            ptr,
            owner: self.owner.clone(),
        }
    }

    // The conversion to a pointer to a base.
    pub fn take_as<B>(&mut self) -> SharedPtr<B>
    where
        T: Upcast<B>,
    {
        std::mem::take(self).cast()
    }

    pub fn cast<B>(mut self) -> SharedPtr<B>
    where
        T: Upcast<B>,
    {
        SharedPtr {
            ptr: T::upcast(self.get()),
            owner: self.owner.take(),
        }
    }

    pub fn dynamic_cast<D: 'static>(&self) -> SharedPtr<D>
    where
        T: Polymorphic,
    {
        let ptr = T::dynamic_cast::<D>(self.get());
        if ptr.is_null() {
            SharedPtr::default()
        } else {
            self.alias(ptr)
        }
    }

    pub fn downgrade(&self) -> WeakPtr<T> {
        WeakPtr {
            ptr: self.get(),
            control: self.owner.as_ref().map(|owner| owner.0.clone()),
        }
    }

    // The old object is deleted once this isn't borrowed, as its destructor may
    // access it.
    pub fn assign(mut this: impl ObjectAccess<Self>, value: Self) {
        let old = this.with_mut(|this| std::mem::replace(this, value));
        drop(old);
    }
}

impl<T: Destructible + 'static> SharedPtr<T> {
    pub fn new(ptr: Ptr<T>) -> Self {
        let object = ptr.clone();
        let delete = move || {
            if !object.is_null() {
                T::delete_object(object)
            }
        };
        Self {
            ptr,
            owner: Some(Owner::new(Box::new(delete))),
        }
    }

    pub fn make<O, Args>(args: Args) -> Self
    where
        T: ConstructibleFrom<Args, O> + ZeroInitialization,
    {
        Self::new(UniquePtr::<T>::make::<O, Args>(args).release())
    }
}

impl<T> WeakPtr<T> {
    pub fn use_count(&self) -> i64 {
        self.control
            .as_ref()
            .map_or(0, |control| control.owners.get())
    }

    pub fn lock(&self) -> SharedPtr<T> {
        match &self.control {
            Some(control) if control.owners.get() != 0 => SharedPtr {
                ptr: self.ptr.clone(),
                owner: Some(Owner::share(control)),
            },
            _ => SharedPtr::default(),
        }
    }
}

impl<T> ObjectAccess<SharedPtr<T>> for &mut SharedPtr<T> {
    fn with<R>(&self, f: impl FnOnce(&SharedPtr<T>) -> R) -> R {
        f(self)
    }

    fn with_mut<R>(&mut self, f: impl FnOnce(&mut SharedPtr<T>) -> R) -> R {
        f(self)
    }
}

impl<T> Default for SharedPtr<T> {
    fn default() -> Self {
        Self {
            ptr: Ptr::null(),
            owner: None,
        }
    }
}

impl<T> Clone for SharedPtr<T> {
    fn clone(&self) -> Self {
        Self {
            ptr: self.ptr.clone(),
            owner: self.owner.clone(),
        }
    }
}

impl<T> crate::IsNothrowMoveConstructible for SharedPtr<T> {
    type Type = crate::TrueType;
}

impl<T> crate::IsCopyConstructible for SharedPtr<T> {
    type Type = crate::TrueType;
}

impl<T: 'static> ByteRepr for SharedPtr<T> {}

impl<T> ZeroInitialization for SharedPtr<T> {
    fn zero_init() -> Self {
        Self::default()
    }
}

impl<T: 'static> Destructible for SharedPtr<T> {
    fn destroy(this: LvalueRef<Self>) {
        let old = this.as_pointer().with_mut(std::mem::take);
        drop(old);
    }
}

impl<T: 'static> Constructor<()> for SharedPtr<T> {
    fn construct(this: Ptr<Self>, _: ()) {
        this.write(Self::default());
    }
}

impl<T: 'static> CopyAssignable for SharedPtr<T> {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        let value = src.as_pointer().with(Self::clone);
        let old = this
            .as_pointer()
            .with_mut(|this| std::mem::replace(this, value));
        drop(old);
        this
    }
}

impl<T: 'static> MoveAssignable for SharedPtr<T> {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        let value = src.as_pointer().with_mut(std::mem::take);
        let old = this
            .as_pointer()
            .with_mut(|this| std::mem::replace(this, value));
        drop(old);
        this
    }
}

impl<T: 'static> Swappable for SharedPtr<T> {
    fn swap(this: LvalueRef<Self>, other: LvalueRef<Self>) {
        this.as_pointer()
            .swap_with(&other.as_pointer(), |p| p.with_mut(std::mem::take));
    }
}

impl<T> Default for WeakPtr<T> {
    fn default() -> Self {
        Self {
            ptr: Ptr::null(),
            control: None,
        }
    }
}

impl<T> Clone for WeakPtr<T> {
    fn clone(&self) -> Self {
        Self {
            ptr: self.ptr.clone(),
            control: self.control.clone(),
        }
    }
}

impl<T> crate::IsNothrowMoveConstructible for WeakPtr<T> {
    type Type = crate::TrueType;
}

impl<T> crate::IsCopyConstructible for WeakPtr<T> {
    type Type = crate::TrueType;
}

impl<T: 'static> ByteRepr for WeakPtr<T> {}

impl<T> ZeroInitialization for WeakPtr<T> {
    fn zero_init() -> Self {
        Self::default()
    }
}

impl<T: 'static> Destructible for WeakPtr<T> {
    fn destroy(this: LvalueRef<Self>) {
        let old = this.as_pointer().with_mut(std::mem::take);
        drop(old);
    }
}

impl<T: 'static> Constructor<()> for WeakPtr<T> {
    fn construct(this: Ptr<Self>, _: ()) {
        this.write(Self::default());
    }
}

impl<T: 'static> CopyAssignable for WeakPtr<T> {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        let value = src.as_pointer().with(Self::clone);
        let old = this
            .as_pointer()
            .with_mut(|this| std::mem::replace(this, value));
        drop(old);
        this
    }
}

impl<T: 'static> MoveAssignable for WeakPtr<T> {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        let value = src.as_pointer().with_mut(std::mem::take);
        let old = this
            .as_pointer()
            .with_mut(|this| std::mem::replace(this, value));
        drop(old);
        this
    }
}

impl<T: 'static> Swappable for WeakPtr<T> {
    fn swap(this: LvalueRef<Self>, other: LvalueRef<Self>) {
        this.as_pointer()
            .swap_with(&other.as_pointer(), |p| p.with_mut(std::mem::take));
    }
}

impl<T: Upcast<B> + 'static, B: 'static> Constructor<(LvalueRef<Const<SharedPtr<T>>>,)>
    for SharedPtr<B>
{
    fn construct(this: Ptr<Self>, (src,): (LvalueRef<Const<SharedPtr<T>>>,)) {
        this.write(src.as_pointer().with(SharedPtr::clone).cast());
    }
}

impl<T: Upcast<B> + 'static, B: 'static> Constructor<(RvalueRef<SharedPtr<T>>,)> for SharedPtr<B> {
    fn construct(this: Ptr<Self>, (src,): (RvalueRef<SharedPtr<T>>,)) {
        this.write(src.as_pointer().with_mut(std::mem::take).cast());
    }
}

impl<T: Upcast<B> + 'static, B: 'static> Constructor<(LvalueRef<Const<SharedPtr<T>>>,)>
    for WeakPtr<B>
{
    fn construct(this: Ptr<Self>, (src,): (LvalueRef<Const<SharedPtr<T>>>,)) {
        this.write(src.as_pointer().with(SharedPtr::clone).cast().downgrade());
    }
}

impl<T: 'static> Constructor<(LvalueRef<Const<WeakPtr<T>>>,)> for WeakPtr<T> {
    fn construct(this: Ptr<Self>, (src,): (LvalueRef<Const<WeakPtr<T>>>,)) {
        this.write(src.as_pointer().with(WeakPtr::clone));
    }
}

impl<T: 'static> Constructor<(RvalueRef<WeakPtr<T>>,)> for WeakPtr<T> {
    fn construct(this: Ptr<Self>, (src,): (RvalueRef<WeakPtr<T>>,)) {
        this.write(src.as_pointer().with_mut(std::mem::take));
    }
}

impl<T: Upcast<B> + Destructible + 'static, B: 'static> Constructor<(RvalueRef<UniquePtr<T>>,)>
    for SharedPtr<B>
{
    fn construct(this: Ptr<Self>, (src,): (RvalueRef<UniquePtr<T>>,)) {
        this.write(SharedPtr::new(src.as_pointer().with_mut(UniquePtr::release)).cast());
    }
}

// As SharedPtr, in the unsafe model.
pub struct SharedPtrUnsafe<T> {
    ptr: *mut T,
    owner: Option<Owner>,
}

// As WeakPtr, in the unsafe model.
pub struct WeakPtrUnsafe<T> {
    ptr: *mut T,
    control: Option<Rc<SharedControl>>,
}

impl<T> SharedPtrUnsafe<T> {
    #[inline]
    pub fn get(&self) -> *mut T {
        self.ptr
    }

    #[inline]
    pub fn is_null(&self) -> bool {
        self.ptr.is_null()
    }

    pub fn use_count(&self) -> i64 {
        self.owner.as_ref().map_or(0, |owner| owner.0.owners.get())
    }

    // A pointer to ptr that shares the ownership of the object.
    pub fn alias<U>(&self, ptr: *mut U) -> SharedPtrUnsafe<U> {
        SharedPtrUnsafe {
            ptr,
            owner: self.owner.clone(),
        }
    }

    // The conversion to a pointer to a base.
    /// # Safety
    /// The pointers are null or point to live objects.
    pub unsafe fn take_as<B>(&mut self) -> SharedPtrUnsafe<B>
    where
        T: UpcastUnsafe<B>,
    {
        unsafe { std::mem::take(self).cast() }
    }

    /// # Safety
    /// The pointers are null or point to live objects.
    pub unsafe fn cast<B>(mut self) -> SharedPtrUnsafe<B>
    where
        T: UpcastUnsafe<B>,
    {
        SharedPtrUnsafe {
            ptr: unsafe { T::upcast(self.get()) },
            owner: self.owner.take(),
        }
    }

    /// # Safety
    /// The pointers are null or point to live objects.
    pub unsafe fn dynamic_cast<D: 'static>(&self) -> SharedPtrUnsafe<D>
    where
        T: PolymorphicUnsafe,
    {
        let ptr = unsafe { T::dynamic_cast::<D>(self.get()) };
        if ptr.is_null() {
            SharedPtrUnsafe::default()
        } else {
            self.alias(ptr)
        }
    }

    pub fn downgrade(&self) -> WeakPtrUnsafe<T> {
        WeakPtrUnsafe {
            ptr: self.get(),
            control: self.owner.as_ref().map(|owner| owner.0.clone()),
        }
    }

    /// # Safety
    /// `this` points to a live object.
    pub unsafe fn assign(this: impl ObjectAccessUnsafe<Self>, value: Self) {
        let old = unsafe { std::ptr::replace(this.into_ptr(), value) };
        drop(old);
    }
}

impl<T: DestructibleUnsafe + 'static> SharedPtrUnsafe<T> {
    /// # Safety
    /// The pointers are null or point to live objects.
    pub unsafe fn new(ptr: *mut T) -> Self {
        let object = ptr;
        let delete = move || {
            if !object.is_null() {
                unsafe { T::delete_object(object) }
            }
        };
        Self {
            ptr,
            owner: Some(Owner::new(Box::new(delete))),
        }
    }

    /// # Safety
    /// The pointers are null or point to live objects.
    pub unsafe fn make<O, Args>(args: Args) -> Self
    where
        T: ConstructibleFromUnsafe<Args, O> + ZeroInitializationUnsafe,
    {
        unsafe { Self::new(UniquePtrUnsafe::<T>::make::<O, Args>(args).release()) }
    }
}

impl<T> WeakPtrUnsafe<T> {
    pub fn use_count(&self) -> i64 {
        self.control
            .as_ref()
            .map_or(0, |control| control.owners.get())
    }

    pub fn lock(&self) -> SharedPtrUnsafe<T> {
        match &self.control {
            Some(control) if control.owners.get() != 0 => SharedPtrUnsafe {
                ptr: self.ptr,
                owner: Some(Owner::share(control)),
            },
            _ => SharedPtrUnsafe::default(),
        }
    }
}

impl<T> Default for SharedPtrUnsafe<T> {
    fn default() -> Self {
        Self {
            ptr: std::ptr::null_mut(),
            owner: None,
        }
    }
}

impl<T> Clone for SharedPtrUnsafe<T> {
    fn clone(&self) -> Self {
        Self {
            ptr: self.ptr,
            owner: self.owner.clone(),
        }
    }
}

impl<T> crate::IsNothrowMoveConstructible for SharedPtrUnsafe<T> {
    type Type = crate::TrueType;
}

impl<T> crate::IsCopyConstructible for SharedPtrUnsafe<T> {
    type Type = crate::TrueType;
}

impl<T> ZeroInitializationUnsafe for SharedPtrUnsafe<T> {
    unsafe fn zero_init() -> Self {
        Self::default()
    }
}

impl<T> DestructibleUnsafe for SharedPtrUnsafe<T> {
    unsafe fn destroy(this: LvalueRefUnsafe<Self>) {
        drop(unsafe { std::ptr::replace(this.as_ptr(), Self::default()) });
    }
}

impl<T> ConstructorUnsafe<()> for SharedPtrUnsafe<T> {
    unsafe fn construct(this: *mut Self, _: ()) {
        unsafe { this.write(Self::default()) }
    }
}

impl<T> CopyAssignableUnsafe for SharedPtrUnsafe<T> {
    unsafe fn copy_assign(
        this: LvalueRefUnsafe<Self>,
        src: LvalueRefUnsafe<Const<Self>>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe {
            let value = (*(src.as_ptr() as *const Self)).clone();
            drop(std::ptr::replace(this.as_ptr(), value));
        }
        this
    }
}

impl<T> MoveAssignableUnsafe for SharedPtrUnsafe<T> {
    unsafe fn move_assign(
        this: LvalueRefUnsafe<Self>,
        src: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe {
            let value = std::ptr::replace(src.as_ptr(), Self::default());
            drop(std::ptr::replace(this.as_ptr(), value));
        }
        this
    }
}

impl<T> SwappableUnsafe for SharedPtrUnsafe<T> {
    unsafe fn swap(this: LvalueRefUnsafe<Self>, other: LvalueRefUnsafe<Self>) {
        unsafe { std::ptr::swap(this.as_ptr(), other.as_ptr()) }
    }
}

impl<T> Default for WeakPtrUnsafe<T> {
    fn default() -> Self {
        Self {
            ptr: std::ptr::null_mut(),
            control: None,
        }
    }
}

impl<T> Clone for WeakPtrUnsafe<T> {
    fn clone(&self) -> Self {
        Self {
            ptr: self.ptr,
            control: self.control.clone(),
        }
    }
}

impl<T> crate::IsNothrowMoveConstructible for WeakPtrUnsafe<T> {
    type Type = crate::TrueType;
}

impl<T> crate::IsCopyConstructible for WeakPtrUnsafe<T> {
    type Type = crate::TrueType;
}

impl<T> ZeroInitializationUnsafe for WeakPtrUnsafe<T> {
    unsafe fn zero_init() -> Self {
        Self::default()
    }
}

impl<T> DestructibleUnsafe for WeakPtrUnsafe<T> {
    unsafe fn destroy(this: LvalueRefUnsafe<Self>) {
        drop(unsafe { std::ptr::replace(this.as_ptr(), Self::default()) });
    }
}

impl<T> ConstructorUnsafe<()> for WeakPtrUnsafe<T> {
    unsafe fn construct(this: *mut Self, _: ()) {
        unsafe { this.write(Self::default()) }
    }
}

impl<T> CopyAssignableUnsafe for WeakPtrUnsafe<T> {
    unsafe fn copy_assign(
        this: LvalueRefUnsafe<Self>,
        src: LvalueRefUnsafe<Const<Self>>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe {
            let value = (*(src.as_ptr() as *const Self)).clone();
            drop(std::ptr::replace(this.as_ptr(), value));
        }
        this
    }
}

impl<T> MoveAssignableUnsafe for WeakPtrUnsafe<T> {
    unsafe fn move_assign(
        this: LvalueRefUnsafe<Self>,
        src: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe {
            let value = std::ptr::replace(src.as_ptr(), Self::default());
            drop(std::ptr::replace(this.as_ptr(), value));
        }
        this
    }
}

impl<T> SwappableUnsafe for WeakPtrUnsafe<T> {
    unsafe fn swap(this: LvalueRefUnsafe<Self>, other: LvalueRefUnsafe<Self>) {
        unsafe { std::ptr::swap(this.as_ptr(), other.as_ptr()) }
    }
}

impl<T: UpcastUnsafe<B>, B> ConstructorUnsafe<(LvalueRefUnsafe<Const<SharedPtrUnsafe<T>>>,)>
    for SharedPtrUnsafe<B>
{
    unsafe fn construct(this: *mut Self, (src,): (LvalueRefUnsafe<Const<SharedPtrUnsafe<T>>>,)) {
        unsafe {
            this.write(SharedPtrUnsafe::clone(&*(src.as_ptr() as *const SharedPtrUnsafe<T>)).cast())
        }
    }
}

impl<T: UpcastUnsafe<B>, B> ConstructorUnsafe<(RvalueRefUnsafe<SharedPtrUnsafe<T>>,)>
    for SharedPtrUnsafe<B>
{
    unsafe fn construct(this: *mut Self, (src,): (RvalueRefUnsafe<SharedPtrUnsafe<T>>,)) {
        unsafe { this.write(std::mem::take(&mut *src.as_ptr()).cast()) }
    }
}

impl<T: UpcastUnsafe<B>, B> ConstructorUnsafe<(LvalueRefUnsafe<Const<SharedPtrUnsafe<T>>>,)>
    for WeakPtrUnsafe<B>
{
    unsafe fn construct(this: *mut Self, (src,): (LvalueRefUnsafe<Const<SharedPtrUnsafe<T>>>,)) {
        unsafe {
            this.write(
                SharedPtrUnsafe::clone(&*(src.as_ptr() as *const SharedPtrUnsafe<T>))
                    .cast()
                    .downgrade(),
            )
        }
    }
}

impl<T> ConstructorUnsafe<(LvalueRefUnsafe<Const<WeakPtrUnsafe<T>>>,)> for WeakPtrUnsafe<T> {
    unsafe fn construct(this: *mut Self, (src,): (LvalueRefUnsafe<Const<WeakPtrUnsafe<T>>>,)) {
        unsafe {
            this.write(WeakPtrUnsafe::clone(
                &*(src.as_ptr() as *const WeakPtrUnsafe<T>),
            ))
        }
    }
}

impl<T> ConstructorUnsafe<(RvalueRefUnsafe<WeakPtrUnsafe<T>>,)> for WeakPtrUnsafe<T> {
    unsafe fn construct(this: *mut Self, (src,): (RvalueRefUnsafe<WeakPtrUnsafe<T>>,)) {
        unsafe { this.write(std::mem::take(&mut *src.as_ptr())) }
    }
}

impl<T: UpcastUnsafe<B> + DestructibleUnsafe + 'static, B>
    ConstructorUnsafe<(RvalueRefUnsafe<UniquePtrUnsafe<T>>,)> for SharedPtrUnsafe<B>
{
    unsafe fn construct(this: *mut Self, (src,): (RvalueRefUnsafe<UniquePtrUnsafe<T>>,)) {
        unsafe { this.write(SharedPtrUnsafe::new((*src.as_ptr()).release()).cast()) }
    }
}
