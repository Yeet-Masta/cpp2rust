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
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct Outer_V {
    pub __vptr: VPtr<Outer_V_VTable>,
}
pub struct Outer_V_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Outer_V, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Outer_V),
    pub __destroy: unsafe fn(*mut Outer_V),
    pub f: unsafe fn(LvalueRef<Outer_V>, i32) -> i32,
}
impl Outer_V {
    const __VTABLE_0: Outer_V_VTable = Outer_V_VTable {
        __type: TypeInfo::of::<Outer_V>(c"N5Outer1VE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Outer_V>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        f: |__this, __a0| pure_virtual_call(),
    };
    pub unsafe fn f_virtual(this: LvalueRef<Outer_V>, __a0: i32) -> i32 {
        let __f = (*(this.as_ptr() as *mut Outer_V)).__vptr.get().f;
        __f(this, __a0)
    }
}
impl Outer_V {
    unsafe fn delete_virtual(__p: *mut Outer_V) {
        let __p = (__p as *mut Outer_V);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Outer_V {
    unsafe fn destroy_virtual(this: LvalueRef<Outer_V>) {
        let __p = (this.as_ptr() as *mut Outer_V);
        let __p = (__p as *mut Outer_V);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Outer_V {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Outer_V>>) {
        let _a0 = (_a0.as_ptr() as *const Outer_V);
        (&raw mut (*this).__vptr).write(VPtr::new(&Outer_V::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Outer_V::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Outer_A {
    pub __base: Outer_V,
    pub k: i32,
}
impl Outer_A {
    const __VTABLE_0: Outer_V_VTable = Outer_V_VTable {
        __type: TypeInfo::of::<Outer_A>(c"N5Outer1AE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Outer_A, __base) as *mut Outer_A);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Outer_A>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Outer_V>() {
                return (base_ptr!(__p, __base) as *mut Outer_V).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Outer_A, __base) as *mut Outer_A);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Outer_A, __base) as *mut Outer_A);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this, __a0| unsafe {
            Outer_A::f(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut Outer_V), Outer_A, __base)
                        as *mut Outer_A),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn f_virtual(this: LvalueRef<Outer_A>, __a0: i32) -> i32 {
        Outer_V::f_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut Outer_A), __base) as *mut Outer_V)),
            __a0,
        )
    }
}
impl Outer_A {
    unsafe fn delete_virtual(__p: *mut Outer_A) {
        let __p = (base_ptr!(__p, __base) as *mut Outer_V);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Outer_A {
    unsafe fn destroy_virtual(this: LvalueRef<Outer_A>) {
        let __p = (this.as_ptr() as *mut Outer_A);
        let __p = (base_ptr!(__p, __base) as *mut Outer_V);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Outer_A {
    pub unsafe fn constructor_1(this: *mut Self, mut k: i32) {
        Outer_V::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Outer_A::__VTABLE_0));
        (&raw mut (*this).k).write(k);
    }
    pub unsafe fn f(this: LvalueRef<Self>, mut v: i32) -> i32 {
        let this = (this.as_ptr() as *mut Outer_A);
        return ((v) + ((*this).k));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Outer_A>>) {
        let _a0 = (_a0.as_ptr() as *const Outer_A);
        Outer_V::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Outer_A::__VTABLE_0));
        (&raw mut (*this).k).write((*_a0).k);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Outer_A>) {
        let _a0 = (_a0.as_ptr() as *mut Outer_A);
        Outer_V::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Outer_A::__VTABLE_0));
        (&raw mut (*this).k).write((*_a0).k);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Outer_H {
    pub p: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Outer {
    __empty: u8,
}
pub unsafe fn call_0(v: LvalueRef<Outer_V>) -> i32 {
    let v = (v.as_ptr() as *mut Outer_V);
    return Outer_V::f_virtual(LvalueRef::bind(&raw mut (*v)), 1);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, Outer_A::constructor_1(3));
    let v: *mut Outer_V = &mut a.__base;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (Outer_V::f_virtual(LvalueRef::bind(&raw mut (*v)), 4)),
        (call_0(LvalueRef::bind(&mut a.__base))),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
