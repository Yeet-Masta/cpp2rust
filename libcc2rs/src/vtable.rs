// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Support for the virtual tables that classes with virtual methods are
// translated to.

use std::any::TypeId;
use std::ffi::CStr;

use crate::{
    ByteRepr, Const, CopyAssignable, CopyAssignableUnsafe, Destructible, DestructibleUnsafe,
    LvalueRef, LvalueRefUnsafe, MoveAssignable, MoveAssignableUnsafe, Ptr, RvalueRef,
    RvalueRefUnsafe, TriviallyDestructible, TriviallyDestructibleUnsafe, ZeroInitialization,
    ZeroInitializationUnsafe,
};

// The pointer of an object to the virtual table T of its class, which its
// constructors set. An assignment to the object doesn't change it.
pub struct VPtr<T: 'static>(Option<&'static T>);

impl<T> VPtr<T> {
    #[inline]
    pub fn new(table: &'static T) -> Self {
        VPtr(Some(table))
    }

    #[inline]
    #[track_caller]
    pub fn get(self) -> &'static T {
        self.0
            .expect("ub: virtual call on an object that is not constructed")
    }
}

impl<T> Clone for VPtr<T> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for VPtr<T> {}

impl<T> ByteRepr for VPtr<T> {
    const IS_OBJECT: bool = true;

    fn byte_size() -> usize {
        size_of::<usize>()
    }
    fn to_bytes(&self, _buf: &mut [u8]) {
        panic!("ub: the bytes of an object with virtual methods are accessed")
    }
    fn from_bytes(_buf: &[u8]) -> Self {
        panic!("ub: the bytes of an object with virtual methods are accessed")
    }
}

impl<T> Default for VPtr<T> {
    #[inline]
    fn default() -> Self {
        VPtr(None)
    }
}

impl<T> ZeroInitialization for VPtr<T> {
    #[inline]
    fn zero_init() -> Self {
        VPtr(None)
    }
}

impl<T> ZeroInitializationUnsafe for VPtr<T> {
    #[inline]
    unsafe fn zero_init() -> Self {
        VPtr(None)
    }
}

impl<T> TriviallyDestructible for VPtr<T> {}
impl<T> TriviallyDestructibleUnsafe for VPtr<T> {}

impl<T> Destructible for VPtr<T> {
    #[inline]
    fn destroy(_: LvalueRef<Self>) {}
}

impl<T> DestructibleUnsafe for VPtr<T> {
    #[inline]
    unsafe fn destroy(_: LvalueRefUnsafe<Self>) {}
}

impl<T> CopyAssignable for VPtr<T> {
    #[inline]
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        this
    }
}

impl<T> CopyAssignableUnsafe for VPtr<T> {
    #[inline]
    unsafe fn copy_assign(
        this: LvalueRefUnsafe<Self>,
        _: LvalueRefUnsafe<Const<Self>>,
    ) -> LvalueRefUnsafe<Self> {
        this
    }
}

impl<T> MoveAssignable for VPtr<T> {
    #[inline]
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        this
    }
}

impl<T> MoveAssignableUnsafe for VPtr<T> {
    #[inline]
    unsafe fn move_assign(
        this: LvalueRefUnsafe<Self>,
        _: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        this
    }
}

// The type of an object with virtual methods, whose name is that of its
// std::type_info.
#[derive(Clone, Copy, Debug)]
pub struct TypeInfo {
    id: TypeId,
    name: &'static CStr,
}

impl TypeInfo {
    pub const fn of<T: 'static>(name: &'static CStr) -> Self {
        TypeInfo {
            id: TypeId::of::<T>(),
            name,
        }
    }

    pub fn name(&self) -> Ptr<i8> {
        Ptr::<i8>::from_string_literal(self.name.to_bytes())
    }

    pub fn name_unsafe(&self) -> *const libc::c_char {
        self.name.as_ptr()
    }
}

impl PartialEq for TypeInfo {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for TypeInfo {}

// The entry of a virtual table for a method without a definition.
#[cold]
#[track_caller]
pub fn pure_virtual_call() -> ! {
    panic!("ub: pure virtual method called")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AsPointer, Ptr};
    use std::cell::RefCell;
    use std::rc::Rc;

    struct Table {
        id: i32,
    }
    static FIRST: Table = Table { id: 1 };
    static SECOND: Table = Table { id: 2 };

    #[test]
    fn assignment_keeps_the_table() {
        let a = Rc::new(RefCell::new(VPtr::new(&FIRST)));
        let b = Rc::new(RefCell::new(VPtr::new(&SECOND)));
        let (pa, pb): (Ptr<VPtr<Table>>, Ptr<VPtr<Table>>) = (a.as_pointer(), b.as_pointer());
        <VPtr<_> as CopyAssignable>::copy_assign(LvalueRef::bind(pa), LvalueRef::bind(pb));
        assert_eq!(a.borrow().get().id, 1);
    }

    #[test]
    fn type_info_compares_types() {
        assert_eq!(TypeInfo::of::<i32>(c"int"), TypeInfo::of::<i32>(c"i32"));
        assert_ne!(TypeInfo::of::<i32>(c"int"), TypeInfo::of::<u32>(c"int"));
    }
}
