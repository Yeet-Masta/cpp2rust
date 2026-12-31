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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct T {
    pub id: i32,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).id).write(i);
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"+".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).id));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
            }
        };
    }
}
impl Destructible for T {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut T);
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"-".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).id));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
            }
        };
        (*this).id = -1_i32;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct B {
    pub b: T,
}
impl B {
    pub unsafe fn constructor_1(this: *mut Self) {
        T::constructor_1(&raw mut (*this).b, 1);
    }
}
impl Destructible for B {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut B);
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"B ".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct M {
    pub __base: B,
    pub t: T,
    pub n: i32,
}
impl Upcast<B> for M {
    unsafe fn upcast(__p: *mut M) -> *mut B {
        (base_ptr!(__p, __base) as *mut B)
    }
}
impl Downcast<M> for B {
    unsafe fn downcast(__p: *mut B) -> *mut M {
        (derived_ptr!(__p, M, __base) as *mut M)
    }
}
impl M {
    pub unsafe fn constructor_1(this: *mut Self, mut n: i32) {
        B::constructor_1(&raw mut (*this).__base);
        T::constructor_1(&raw mut (*this).t, 9);
        (&raw mut (*this).n).write(n);
    }
}
impl Destructible for M {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut M);
        '__body: {
            object!(l, T::constructor_1(8));
            if (((*this).n) == (1)) {
                break '__body;
            }
            if (((*this).n) == (2)) {
                object!(k, T::constructor_1(7));
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"x ".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
                break '__body;
            }
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"m ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).t));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct V {
    pub __vptr: VPtr<V_VTable>,
    pub t: T,
}
pub struct V_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut V, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut V),
    pub __destroy: unsafe fn(*mut V),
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
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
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
    unsafe fn delete_virtual(__p: *mut V) {
        let __p = (__p as *mut V);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl V {
    unsafe fn destroy_virtual(this: LvalueRef<V>) {
        let __p = (this.as_ptr() as *mut V);
        let __p = (__p as *mut V);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl V {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<V>>) {
        let _a0 = (_a0.as_ptr() as *const V);
        (&raw mut (*this).__vptr).write(VPtr::new(&V::__VTABLE_0));
        (&raw mut (*this).t).write((*_a0).t.clone());
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&V::__VTABLE_0));
        T::constructor_1(&raw mut (*this).t, 3);
    }
}
impl Destructible for V {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut V);
        (&raw mut (*this).__vptr).write(VPtr::new(&V::__VTABLE_0));
        '__body: {
            object!(l, T::constructor_1(2));
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"V ".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).t));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct W {
    pub __base: V,
    pub w: T,
}
impl W {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<W>(c"1W"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, W, __base) as *mut W);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<W>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<V>() {
                return (base_ptr!(__p, __base) as *mut V).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, W, __base) as *mut W);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, W, __base) as *mut W);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Upcast<V> for W {
    unsafe fn upcast(__p: *mut W) -> *mut V {
        (base_ptr!(__p, __base) as *mut V)
    }
}
impl Downcast<W> for V {
    unsafe fn downcast(__p: *mut V) -> *mut W {
        (derived_ptr!(__p, W, __base) as *mut W)
    }
}
impl Polymorphic for W {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut W) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut V);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl W {
    unsafe fn delete_virtual(__p: *mut W) {
        let __p = (base_ptr!(__p, __base) as *mut V);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl W {
    unsafe fn destroy_virtual(this: LvalueRef<W>) {
        let __p = (this.as_ptr() as *mut W);
        let __p = (base_ptr!(__p, __base) as *mut V);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl W {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<W>>) {
        let _a0 = (_a0.as_ptr() as *const W);
        V::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&W::__VTABLE_0));
        (&raw mut (*this).w).write((*_a0).w.clone());
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        V::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&W::__VTABLE_0));
        T::constructor_1(&raw mut (*this).w, 4);
    }
}
impl Destructible for W {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut W);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&W::__VTABLE_0));
        '__body: {
            object!(l, T::constructor_1(5));
            if ((*this).__base.t.id != 0) {
                break '__body;
            }
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).w));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                {
                    object!(m, M::constructor_1(i));
                }
                {
                    (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                };
            }
            i.postfix_inc();
        }
    }
    {
        object!(w, W::constructor_1());
    }
    let mut v: *mut V = (base_ptr!(
        {
            let __p: *mut W = Box::leak(Box::new(<W>::zero_init()));
            W::constructor_1(__p);
            __p
        },
        __base
    ) as *mut V);
    {
        let __p = v;
        if !__p.is_null() {
            let __p = (__p as *mut V);
            let __f = (*__p).__vptr.get().__delete;
            __f(__p);
        }
    };
    {
        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
