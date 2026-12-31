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
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct S {
    pub __vptr: VPtr<S_VTable>,
    pub id: i32,
}
pub struct S_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut S, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut S),
    pub __destroy: unsafe fn(*mut S),
    pub area: unsafe fn(LvalueRef<Const<S>>) -> f64,
}
impl S {
    const __VTABLE_0: S_VTable = S_VTable {
        __type: TypeInfo::of::<S>(c"1S"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<S>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        area: |__this| pure_virtual_call(),
    };
    pub unsafe fn area_virtual(this: LvalueRef<Const<S>>) -> f64 {
        let __f = (*(this.as_ptr() as *const S)).__vptr.get().area;
        __f(this)
    }
}
impl Polymorphic for S {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut S) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut S);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl S {
    unsafe fn delete_virtual(__p: *mut S) {
        let __p = (__p as *mut S);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl S {
    unsafe fn destroy_virtual(this: LvalueRef<S>) {
        let __p = (this.as_ptr() as *mut S);
        let __p = (__p as *mut S);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).__vptr).write(VPtr::new(&S::__VTABLE_0));
        (&raw mut (*this).id).write(i);
    }
    pub unsafe fn twice(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const S);
        return (((*this).id) * (2));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<S>>) {
        let _a0 = (_a0.as_ptr() as *const S);
        (&raw mut (*this).__vptr).write(VPtr::new(&S::__VTABLE_0));
        (&raw mut (*this).id).write((*_a0).id);
    }
}
impl Destructible for S {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut S);
        (&raw mut (*this).__vptr).write(VPtr::new(&S::__VTABLE_0));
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
pub struct Q {
    pub __base: S,
    pub s: f64,
}
impl Q {
    const __VTABLE_0: S_VTable = S_VTable {
        __type: TypeInfo::of::<Q>(c"1Q"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Q, __base) as *mut Q);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Q>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<S>() {
                return (base_ptr!(__p, __base) as *mut S).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Q, __base) as *mut Q);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Q, __base) as *mut Q);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        area: |__this| unsafe {
            Q::area(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const S), Q, __base) as *const Q),
            ))
        },
    };
    pub unsafe fn area_virtual(this: LvalueRef<Const<Q>>) -> f64 {
        S::area_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Q), __base) as *const S),
        ))
    }
}
impl Upcast<S> for Q {
    unsafe fn upcast(__p: *mut Q) -> *mut S {
        (base_ptr!(__p, __base) as *mut S)
    }
}
impl Downcast<Q> for S {
    unsafe fn downcast(__p: *mut S) -> *mut Q {
        (derived_ptr!(__p, Q, __base) as *mut Q)
    }
}
impl Polymorphic for Q {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Q) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut S);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Q {
    unsafe fn delete_virtual(__p: *mut Q) {
        let __p = (base_ptr!(__p, __base) as *mut S);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Q {
    unsafe fn destroy_virtual(this: LvalueRef<Q>) {
        let __p = (this.as_ptr() as *mut Q);
        let __p = (base_ptr!(__p, __base) as *mut S);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Q {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32, mut s: f64) {
        S::constructor_1(&raw mut (*this).__base, i);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Q::__VTABLE_0));
        (&raw mut (*this).s).write(s);
    }
    pub unsafe fn area(this: LvalueRef<Const<Self>>) -> f64 {
        let this = (this.as_ptr() as *const Q);
        return (((*this).s) * ((*this).s));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Q>>) {
        let _a0 = (_a0.as_ptr() as *const Q);
        S::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Q::__VTABLE_0));
        (&raw mut (*this).s).write((*_a0).s);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Q>) {
        let _a0 = (_a0.as_ptr() as *mut Q);
        S::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Q::__VTABLE_0));
        (&raw mut (*this).s).write((*_a0).s);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(q, Q::constructor_1(7, 3_f64));
    let mut p: *mut S = (&mut q.__base as *mut S);
    libc::printf(
        c"%d %.1f %d\n".as_ptr() as *const libc::c_char,
        ((*p).id),
        (S::area_virtual(LvalueRef::bind(&raw const (*(p).cast_const())))),
        (S::twice(LvalueRef::bind(&raw const (*(p).cast_const())))),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
