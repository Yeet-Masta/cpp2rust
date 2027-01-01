// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The virtual bases of classes. All the bases of an object that have the same
// virtual base share one object of it, which the complete object has. As the
// layout of a Rust struct doesn't depend on whether it is a base, each class
// has storage for its virtual bases, and pointers to those that it uses.

use std::any::{Any, TypeId};
use std::rc::Rc;

use crate::{
    ByteRepr, Const, CopyAssignable, CopyAssignableUnsafe, Destructible, DestructibleUnsafe, Field,
    LvalueRef, LvalueRefUnsafe, MoveAssignable, MoveAssignableUnsafe, Ptr, Record, RvalueRef,
    RvalueRefUnsafe, ZeroInitialization, ZeroInitializationUnsafe, field_ptr,
};

// The storage of a virtual base T of a class.
pub struct VirtualBase<T> {
    object: T,
    // The base that is used, which is `object` in a complete object.
    active: Ptr<T>,
    is_complete: bool,
    // A Ptr to the object whose virtual tables `object` has.
    owner: Option<Rc<dyn Any>>,
}

impl<T: Record + ZeroInitialization> VirtualBase<T> {
    // Prepares the storage for the construction of the base, whose pointer is
    // `shared` unless the object is complete, and returns that pointer.
    pub fn init(this: Ptr<Self>, is_complete: bool, shared: Ptr<T>) -> Ptr<T> {
        let active = if is_complete {
            field_ptr!(this, object)
        } else {
            shared
        };
        this.write(Self {
            object: T::zero_init(),
            active: active.clone(),
            is_complete,
            owner: None,
        });
        active
    }
}

impl<T: Record> VirtualBase<T> {
    pub fn set_owner<O: ByteRepr>(base: Ptr<T>, owner: Ptr<O>) {
        base.derived_ptr::<Self>(0)
            .with_mut(|storage| storage.owner = Some(Rc::new(owner)));
    }

    // The object that the virtual functions of the base are called on.
    pub fn owner<O: ByteRepr>(base: &Ptr<T>) -> Ptr<O> {
        base.derived_ptr::<Self>(0)
            .with(|storage| storage.owner.clone())
            .and_then(|owner| owner.downcast_ref::<Ptr<O>>().cloned())
            .expect("ub: virtual call on an object that is not constructed")
    }
}

impl<T: ZeroInitialization> ZeroInitialization for VirtualBase<T> {
    fn zero_init() -> Self {
        Self {
            object: T::zero_init(),
            active: Ptr::null(),
            is_complete: false,
            owner: None,
        }
    }
}

impl<T: ByteRepr> ByteRepr for VirtualBase<T> {
    fn locate(&self, offset: usize, ty: TypeId) -> Option<&dyn Any> {
        if offset == 0 && ty == TypeId::of::<Self>() {
            return Some(self);
        }
        self.object.locate(offset, ty)
    }

    fn locate_mut(&mut self, offset: usize, ty: TypeId) -> Option<&mut dyn Any> {
        if offset == 0 && ty == TypeId::of::<Self>() {
            return Some(self);
        }
        self.object.locate_mut(offset, ty)
    }

    fn len_at(&self, offset: usize) -> Option<usize> {
        self.object.len_at(offset)
    }

    const IS_OBJECT: bool = true;

    fn byte_size() -> usize {
        T::byte_size()
    }
    fn to_bytes(&self, _buf: &mut [u8]) {
        panic!("ub: the bytes of an object with virtual bases are accessed")
    }
    fn from_bytes(_buf: &[u8]) -> Self {
        panic!("ub: the bytes of an object with virtual bases are accessed")
    }
}

pub struct VirtualBaseFields {
    pub object: VirtualBaseObject,
}

#[derive(Clone, Copy)]
pub struct VirtualBaseObject;

impl<T: Record> Field<VirtualBase<T>> for VirtualBaseObject {
    type Type = T;
    const OFFSET: usize = 0;
    fn get(s: &VirtualBase<T>) -> &T {
        &s.object
    }
    fn get_mut(s: &mut VirtualBase<T>) -> &mut T {
        &mut s.object
    }
}

impl<T: Record> Record for VirtualBase<T> {
    type Fields = VirtualBaseFields;
    const FIELDS: VirtualBaseFields = VirtualBaseFields {
        object: VirtualBaseObject,
    };
}

impl<T: Record + Destructible> Destructible for VirtualBase<T> {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if this.with(|storage| storage.is_complete) {
            T::destroy(LvalueRef::bind(field_ptr!(this, object)));
        }
    }
}

impl<T: Record + CopyAssignable> CopyAssignable for VirtualBase<T> {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        let to = this.as_pointer().with(|storage| storage.active.clone());
        let from = src.const_cast().with(|storage| storage.active.clone());
        T::copy_assign(LvalueRef::bind(to), LvalueRef::bind(from));
        this
    }
}

impl<T: Record + MoveAssignable> MoveAssignable for VirtualBase<T> {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        let to = this.as_pointer().with(|storage| storage.active.clone());
        let from = src.as_pointer().with(|storage| storage.active.clone());
        T::move_assign(LvalueRef::bind(to), RvalueRef::bind(from));
        this
    }
}

// As VirtualBase, in the unsafe model.
#[repr(C)]
pub struct VirtualBaseUnsafe<T> {
    object: T,
    active: *mut T,
    is_complete: bool,
    owner: *mut (),
}

impl<T: ZeroInitializationUnsafe> VirtualBaseUnsafe<T> {
    /// # Safety
    /// `this` can be written to.
    pub unsafe fn init(this: *mut Self, is_complete: bool, shared: *mut T) -> *mut T {
        unsafe {
            let active = if is_complete {
                &raw mut (*this).object
            } else {
                shared
            };
            this.write(Self {
                object: T::zero_init(),
                active,
                is_complete,
                owner: std::ptr::null_mut(),
            });
            active
        }
    }
}

impl<T> VirtualBaseUnsafe<T> {
    /// # Safety
    /// `base` is the virtual base of a live object.
    pub unsafe fn set_owner<O>(base: *mut T, owner: *mut O) {
        unsafe { (*base.cast::<Self>()).owner = owner.cast() }
    }

    /// # Safety
    /// `base` is the virtual base of an object of class O.
    pub unsafe fn owner<O>(base: *mut T) -> *mut O {
        unsafe { (*base.cast::<Self>()).owner.cast() }
    }
}

// The pointer in field `field` to a virtual base of the object that `ptr`
// points to. The base of null is null.
#[macro_export]
macro_rules! virtual_base_ptr {
    ($ptr:expr, $field:ident) => {{
        let __p = $ptr;
        if __p.is_null() {
            ::core::ptr::null_mut()
        } else {
            (*__p).$field
        }
    }};
}

impl<T: 'static> ByteRepr for VirtualBaseUnsafe<T> {}

impl<T: ZeroInitializationUnsafe> ZeroInitializationUnsafe for VirtualBaseUnsafe<T> {
    unsafe fn zero_init() -> Self {
        Self {
            object: unsafe { T::zero_init() },
            active: std::ptr::null_mut(),
            is_complete: false,
            owner: std::ptr::null_mut(),
        }
    }
}

impl<T: DestructibleUnsafe> DestructibleUnsafe for VirtualBaseUnsafe<T> {
    unsafe fn destroy(this: LvalueRefUnsafe<Self>) {
        unsafe {
            let this = this.as_ptr();
            if (*this).is_complete {
                T::destroy(LvalueRefUnsafe::bind(&raw mut (*this).object));
            }
        }
    }
}

impl<T: CopyAssignableUnsafe> CopyAssignableUnsafe for VirtualBaseUnsafe<T> {
    unsafe fn copy_assign(
        this: LvalueRefUnsafe<Self>,
        src: LvalueRefUnsafe<Const<Self>>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe {
            T::copy_assign(
                LvalueRefUnsafe::bind((*this.as_ptr()).active),
                LvalueRefUnsafe::bind((*src.as_const_ptr()).active.cast_const()),
            );
        }
        this
    }
}

impl<T: MoveAssignableUnsafe> MoveAssignableUnsafe for VirtualBaseUnsafe<T> {
    unsafe fn move_assign(
        this: LvalueRefUnsafe<Self>,
        src: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe {
            T::move_assign(
                LvalueRefUnsafe::bind((*this.as_ptr()).active),
                RvalueRefUnsafe::bind((*src.as_ptr()).active),
            );
        }
        this
    }
}
