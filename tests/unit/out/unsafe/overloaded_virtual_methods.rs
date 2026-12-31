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
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct V {
    pub __vptr: VPtr<V_VTable>,
}
pub struct V_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut V, ::std::any::TypeId) -> *mut (),
    pub visit_1: unsafe fn(LvalueRef<V>, LvalueRef<Const<A>>),
    pub visit_2: unsafe fn(LvalueRef<V>, LvalueRef<Const<B>>),
}
impl V {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<V>(c"1V"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<V>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        visit_1: |__this, __a0| pure_virtual_call(),
        visit_2: |__this, __a0| pure_virtual_call(),
    };
    pub unsafe fn visit_1_virtual(this: LvalueRef<V>, __a0: LvalueRef<Const<A>>) {
        let __f = (*(this.as_ptr() as *mut V)).__vptr.get().visit_1;
        __f(this, __a0)
    }
    pub unsafe fn visit_2_virtual(this: LvalueRef<V>, __a0: LvalueRef<Const<B>>) {
        let __f = (*(this.as_ptr() as *mut V)).__vptr.get().visit_2;
        __f(this, __a0)
    }
}
impl Polymorphic for V {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut V) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut V);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl V {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&V::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<V>>) {
        let _a0 = (_a0.as_ptr() as *const V);
        (&raw mut (*this).__vptr).write(VPtr::new(&V::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<V>) {
        let _a0 = (_a0.as_ptr() as *mut V);
        (&raw mut (*this).__vptr).write(VPtr::new(&V::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct A {
    pub x: i32,
}
impl A {
    pub unsafe fn accept(this: LvalueRef<Const<Self>>, v: LvalueRef<V>) {
        let this = (this.as_ptr() as *const A);
        let v = (v.as_ptr() as *mut V);
        V::visit_1_virtual(LvalueRef::bind(&raw mut (*v)), LvalueRef::bind(&(*this)));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for A {
    fn default() -> Self {
        unsafe { A { x: 1 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct B {
    pub y: i32,
}
impl B {
    pub unsafe fn accept(this: LvalueRef<Const<Self>>, v: LvalueRef<V>) {
        let this = (this.as_ptr() as *const B);
        let v = (v.as_ptr() as *mut V);
        V::visit_2_virtual(LvalueRef::bind(&raw mut (*v)), LvalueRef::bind(&(*this)));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for B {
    fn default() -> Self {
        unsafe { B { y: 2 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct P {
    pub __base: V,
    pub n: i32,
}
impl P {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<P>(c"1P"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, P, __base) as *mut P);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<P>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<V>() {
                return (base_ptr!(__p, __base) as *mut V).cast();
            }
            ::core::ptr::null_mut()
        },
        visit_1: |__this, __a0| unsafe {
            P::visit_1(
                LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut V), P, __base) as *mut P)),
                __a0,
            )
        },
        visit_2: |__this, __a0| unsafe {
            P::visit_2(
                LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut V), P, __base) as *mut P)),
                __a0,
            )
        },
    };
    pub unsafe fn visit_1_virtual(this: LvalueRef<P>, __a0: LvalueRef<Const<A>>) {
        V::visit_1_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut P), __base) as *mut V)),
            __a0,
        )
    }
    pub unsafe fn visit_2_virtual(this: LvalueRef<P>, __a0: LvalueRef<Const<B>>) {
        V::visit_2_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut P), __base) as *mut V)),
            __a0,
        )
    }
}
impl Upcast<V> for P {
    unsafe fn upcast(__p: *mut P) -> *mut V {
        (base_ptr!(__p, __base) as *mut V)
    }
}
impl Downcast<P> for V {
    unsafe fn downcast(__p: *mut V) -> *mut P {
        (derived_ptr!(__p, P, __base) as *mut P)
    }
}
impl Polymorphic for P {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut P) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut V);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl P {
    pub unsafe fn visit_1(this: LvalueRef<Self>, a: LvalueRef<Const<A>>) {
        let this = (this.as_ptr() as *mut P);
        let a = (a.as_ptr() as *const A);
        (*this).n += (*a).x;
    }
    pub unsafe fn visit_2(this: LvalueRef<Self>, b: LvalueRef<Const<B>>) {
        let this = (this.as_ptr() as *mut P);
        let b = (b.as_ptr() as *const B);
        (*this).n += ((10) * ((*b).y));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        V::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&P::__VTABLE_0));
        (&raw mut (*this).n).write(0);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<P>>) {
        let _a0 = (_a0.as_ptr() as *const P);
        V::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&P::__VTABLE_0));
        (&raw mut (*this).n).write((*_a0).n);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<P>) {
        let _a0 = (_a0.as_ptr() as *mut P);
        V::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&P::__VTABLE_0));
        (&raw mut (*this).n).write((*_a0).n);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Q {
    pub __base: V,
}
impl Q {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<Q>(c"1Q"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Q, __base) as *mut Q);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Q>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<V>() {
                return (base_ptr!(__p, __base) as *mut V).cast();
            }
            ::core::ptr::null_mut()
        },
        visit_1: |__this, __a0| unsafe {
            Q::visit_3(
                LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut V), Q, __base) as *mut Q)),
                __a0,
            )
        },
        visit_2: |__this, __a0| unsafe {
            Q::visit_1(
                LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut V), Q, __base) as *mut Q)),
                __a0,
            )
        },
    };
    pub unsafe fn visit_1_virtual(this: LvalueRef<Q>, __a0: LvalueRef<Const<B>>) {
        V::visit_2_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut Q), __base) as *mut V)),
            __a0,
        )
    }
    pub unsafe fn visit_3_virtual(this: LvalueRef<Q>, __a0: LvalueRef<Const<A>>) {
        V::visit_1_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut Q), __base) as *mut V)),
            __a0,
        )
    }
}
impl Upcast<V> for Q {
    unsafe fn upcast(__p: *mut Q) -> *mut V {
        (base_ptr!(__p, __base) as *mut V)
    }
}
impl Downcast<Q> for V {
    unsafe fn downcast(__p: *mut V) -> *mut Q {
        (derived_ptr!(__p, Q, __base) as *mut Q)
    }
}
impl Polymorphic for Q {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Q) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut V);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Q {
    pub unsafe fn visit_1(this: LvalueRef<Self>, b: LvalueRef<Const<B>>) {
        let this = (this.as_ptr() as *mut Q);
        let b = (b.as_ptr() as *const B);
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"B".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            };
            {
                (*libcc2rs::cout_unsafe()).put(((*b).y));
            }
        };
    }
    pub unsafe fn visit_2(this: LvalueRef<Self>, mut _a0: i32) {
        let this = (this.as_ptr() as *mut Q);
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"int".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        };
    }
    pub unsafe fn visit_3(this: LvalueRef<Self>, a: LvalueRef<Const<A>>) {
        let this = (this.as_ptr() as *mut Q);
        let a = (a.as_ptr() as *const A);
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"A".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            };
            {
                (*libcc2rs::cout_unsafe()).put(((*a).x));
            }
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        V::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Q::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Q>>) {
        let _a0 = (_a0.as_ptr() as *const Q);
        V::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Q::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Q>) {
        let _a0 = (_a0.as_ptr() as *mut Q);
        V::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Q::__VTABLE_0));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(p, P::constructor_1());
    object!(q, Q::constructor_1());
    let mut a: A = <A>::default();
    let mut b: B = <B>::default();
    A::accept(
        LvalueRef::bind(&raw const a),
        LvalueRef::bind(&mut p.__base),
    );
    B::accept(
        LvalueRef::bind(&raw const b),
        LvalueRef::bind(&mut p.__base),
    );
    A::accept(
        LvalueRef::bind(&raw const a),
        LvalueRef::bind(&mut q.__base),
    );
    B::accept(
        LvalueRef::bind(&raw const b),
        LvalueRef::bind(&mut q.__base),
    );
    Q::visit_2(LvalueRef::bind(&raw mut q), 3);
    {
        {
            (*libcc2rs::cout_unsafe()).put((p.n));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
