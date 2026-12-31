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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Obs {
    pub __vptr: VPtr<Obs_VTable>,
}
pub struct Obs_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Obs, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Obs),
    pub __destroy: unsafe fn(*mut Obs),
    pub on: unsafe fn(LvalueRef<Obs>, i32) -> i32,
}
impl Obs {
    const __VTABLE_0: Obs_VTable = Obs_VTable {
        __type: TypeInfo::of::<Obs>(c"3Obs"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Obs>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        on: |__this, __a0| pure_virtual_call(),
    };
    pub unsafe fn on_virtual(this: LvalueRef<Obs>, __a0: i32) -> i32 {
        let __f = (*(this.as_ptr() as *mut Obs)).__vptr.get().on;
        __f(this, __a0)
    }
}
impl Polymorphic for Obs {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Obs) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Obs);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Obs {
    unsafe fn delete_virtual(__p: *mut Obs) {
        let __p = (__p as *mut Obs);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Obs {
    unsafe fn destroy_virtual(this: LvalueRef<Obs>) {
        let __p = (this.as_ptr() as *mut Obs);
        let __p = (__p as *mut Obs);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Obs {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Obs>>) {
        let _a0 = (_a0.as_ptr() as *const Obs);
        (&raw mut (*this).__vptr).write(VPtr::new(&Obs::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Obs::__VTABLE_0));
    }
}
impl Destructible for Obs {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Obs);
        (&raw mut (*this).__vptr).write(VPtr::new(&Obs::__VTABLE_0));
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
pub struct P {
    pub __base: Obs,
}
impl P {
    const __VTABLE_0: Obs_VTable = Obs_VTable {
        __type: TypeInfo::of::<P>(c"1P"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, P, __base) as *mut P);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<P>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Obs>() {
                return (base_ptr!(__p, __base) as *mut Obs).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, P, __base) as *mut P);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, P, __base) as *mut P);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        on: |__this, __a0| unsafe {
            P::on(
                LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut Obs), P, __base) as *mut P)),
                __a0,
            )
        },
    };
    pub unsafe fn on_virtual(this: LvalueRef<P>, __a0: i32) -> i32 {
        Obs::on_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut P), __base) as *mut Obs)),
            __a0,
        )
    }
}
impl Upcast<Obs> for P {
    unsafe fn upcast(__p: *mut P) -> *mut Obs {
        (base_ptr!(__p, __base) as *mut Obs)
    }
}
impl Downcast<P> for Obs {
    unsafe fn downcast(__p: *mut Obs) -> *mut P {
        (derived_ptr!(__p, P, __base) as *mut P)
    }
}
impl Polymorphic for P {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut P) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Obs);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl P {
    unsafe fn delete_virtual(__p: *mut P) {
        let __p = (base_ptr!(__p, __base) as *mut Obs);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl P {
    unsafe fn destroy_virtual(this: LvalueRef<P>) {
        let __p = (this.as_ptr() as *mut P);
        let __p = (base_ptr!(__p, __base) as *mut Obs);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl P {
    pub unsafe fn on(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *mut P);
        return ((x) + (1));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<P>>) {
        let _a0 = (_a0.as_ptr() as *const P);
        Obs::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&P::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<P>) {
        let _a0 = (_a0.as_ptr() as *mut P);
        Obs::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&P::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Obs::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&P::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Q_Obs_ {
    pub p: *mut Obs,
    pub n: i32,
}
impl Q_Obs_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut q: *mut Obs) {
        (&raw mut (*this).p).write(q);
        (&raw mut (*this).n).write(2);
    }
    pub unsafe fn swap(this: LvalueRef<Self>, o: LvalueRef<Q_Obs_>) {
        let this = (this.as_ptr() as *mut Q_Obs_);
        let o = (o.as_ptr() as *mut Q_Obs_);
        swap((&mut (*this).p).bind_lvalue(), (&mut (*o).p).bind_lvalue());
        swap((&mut (*this).n).bind_lvalue(), (&mut (*o).n).bind_lvalue());
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Q_Obs_);
        (*this).p = std::ptr::null_mut();
    }
}
impl Default for Q_Obs_ {
    fn default() -> Self {
        unsafe {
            Q_Obs_ {
                p: std::ptr::null_mut(),
                n: 1,
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(x, P::constructor_1());
    let mut a: Q_Obs_ = <Q_Obs_>::default();
    object!(b, Q_Obs_::constructor_2((&mut x.__base as *mut Obs)));
    Q_Obs_::swap(LvalueRef::bind(&raw mut a), LvalueRef::bind(&mut b));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (Obs::on_virtual(LvalueRef::bind(&raw mut (*a.p)), 3)),
        (((b.p).is_null()) as i32),
    );
    Q_Obs_::reset(LvalueRef::bind(&raw mut a));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (!(!(a.p).is_null()) as i32),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
