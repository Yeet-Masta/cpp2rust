#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct B {
    pub __vptr: VPtr<B_VTable>,
    pub x: i32,
}
pub struct B_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut B, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut B),
    pub __destroy: unsafe fn(*mut B),
    pub f: unsafe fn(LvalueRef<B>) -> i32,
}
impl B {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| unsafe { B::f(LvalueRef::bind((__this.as_ptr() as *mut B))) },
    };
    pub unsafe fn f_virtual(this: LvalueRef<B>) -> i32 {
        let __f = (*(this.as_ptr() as *mut B)).__vptr.get().f;
        __f(this)
    }
}
impl Polymorphic for B {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut B) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut B);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl B {
    unsafe fn delete_virtual(__p: *mut B) {
        let __p = (__p as *mut B);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl B {
    unsafe fn destroy_virtual(this: LvalueRef<B>) {
        let __p = (this.as_ptr() as *mut B);
        let __p = (__p as *mut B);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl B {
    pub unsafe fn f(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut B);
        return (*this).x;
    }
    pub unsafe fn g(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut B);
        return ((B::f_virtual(LvalueRef::bind(this))) + (100));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<B>>) {
        let _a0 = (_a0.as_ptr() as *const B);
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).x).write((*_a0).x);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).x).write(1);
    }
}
impl Destructible for B {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut B);
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct D {
    pub __base: B,
    pub y: i32,
}
impl D {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<D>(c"1D"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, D, __base) as *mut D);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return (base_ptr!(__p, __base) as *mut B).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, D, __base) as *mut D);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, D, __base) as *mut D);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| unsafe {
            D::f(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *mut B), D, __base) as *mut D),
            ))
        },
    };
    pub unsafe fn f_virtual(this: LvalueRef<D>) -> i32 {
        B::f_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *mut D), __base) as *mut B),
        ))
    }
}
impl Upcast<B> for D {
    unsafe fn upcast(__p: *mut D) -> *mut B {
        (base_ptr!(__p, __base) as *mut B)
    }
}
impl Downcast<D> for B {
    unsafe fn downcast(__p: *mut B) -> *mut D {
        (derived_ptr!(__p, D, __base) as *mut D)
    }
}
impl Polymorphic for D {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut D) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut B);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl D {
    unsafe fn delete_virtual(__p: *mut D) {
        let __p = (base_ptr!(__p, __base) as *mut B);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl D {
    unsafe fn destroy_virtual(this: LvalueRef<D>) {
        let __p = (this.as_ptr() as *mut D);
        let __p = (base_ptr!(__p, __base) as *mut B);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl D {
    pub unsafe fn f(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut D);
        return (((*this).__base.x) + ((*this).y));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<D>>) {
        let _a0 = (_a0.as_ptr() as *const D);
        B::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
        (&raw mut (*this).y).write((*_a0).y);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<D>) {
        let _a0 = (_a0.as_ptr() as *mut D);
        B::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
        (&raw mut (*this).y).write((*_a0).y);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        B::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
        (&raw mut (*this).y).write(2);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct E {
    pub __base: D,
}
impl E {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<E>(c"1E"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, E, __base.__base) as *mut E);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<E>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return (base_ptr!(__p, __base) as *mut D).cast();
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return (base_ptr!(__p, __base.__base) as *mut B).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, E, __base.__base) as *mut E);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, E, __base.__base) as *mut E);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| unsafe {
            E::f(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *mut B), E, __base.__base) as *mut E),
            ))
        },
    };
    pub unsafe fn f_virtual(this: LvalueRef<E>) -> i32 {
        B::f_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *mut E), __base.__base) as *mut B),
        ))
    }
}
impl Upcast<D> for E {
    unsafe fn upcast(__p: *mut E) -> *mut D {
        (base_ptr!(__p, __base) as *mut D)
    }
}
impl Downcast<E> for D {
    unsafe fn downcast(__p: *mut D) -> *mut E {
        (derived_ptr!(__p, E, __base) as *mut E)
    }
}
impl Upcast<B> for E {
    unsafe fn upcast(__p: *mut E) -> *mut B {
        (base_ptr!(__p, __base.__base) as *mut B)
    }
}
impl Downcast<E> for B {
    unsafe fn downcast(__p: *mut B) -> *mut E {
        (derived_ptr!(__p, E, __base.__base) as *mut E)
    }
}
impl Polymorphic for E {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut E) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut B);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl E {
    unsafe fn delete_virtual(__p: *mut E) {
        let __p = (base_ptr!(__p, __base.__base) as *mut B);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl E {
    unsafe fn destroy_virtual(this: LvalueRef<E>) {
        let __p = (this.as_ptr() as *mut E);
        let __p = (base_ptr!(__p, __base.__base) as *mut B);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl E {
    pub unsafe fn f(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut E);
        return ((D::f(LvalueRef::bind(&raw mut (*this).__base))) * (10));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        D::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&E::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<E>>) {
        let _a0 = (_a0.as_ptr() as *const E);
        D::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&E::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<E>) {
        let _a0 = (_a0.as_ptr() as *mut E);
        D::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&E::__VTABLE_0));
    }
}
pub unsafe fn call_0(b: LvalueRef<B>) -> i32 {
    let b = (b.as_ptr() as *mut B);
    return B::f_virtual(LvalueRef::bind(&raw mut (*b)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(b, B::constructor_1());
    object!(d, D::constructor_1());
    object!(e, E::constructor_1());
    let mut p: [*mut B; 3] = [
        (&mut b as *mut B),
        (&mut d.__base as *mut B),
        (&mut e.__base.__base as *mut B),
    ];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                libc::printf(
                    c"%d %d %d\n".as_ptr() as *const libc::c_char,
                    (B::f_virtual(LvalueRef::bind(&raw mut (*p[(i) as usize])))),
                    (call_0(LvalueRef::bind(&mut (*p[(i) as usize])))),
                    (B::g(LvalueRef::bind(&raw mut (*p[(i) as usize])))),
                );
            }
            i.postfix_inc();
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
