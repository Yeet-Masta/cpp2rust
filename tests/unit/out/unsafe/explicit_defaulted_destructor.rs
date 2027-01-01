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
#[derive(CppRecord)]
pub struct N {
    pub p: *mut i32,
}
impl N {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: RvalueRef<N>) {
        let o = o.as_ptr() as *mut N;
        (&raw mut (*this).p).write((*o).p);
        (*o).p = std::ptr::null_mut();
    }
}
impl Destructible for N {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut N;
        if !((*this).p).is_null() {
            (*(*this).p).postfix_inc();
        }
    }
}
impl Default for N {
    fn default() -> Self {
        unsafe {
            N {
                p: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct W {
    pub a: N,
    pub x: i32,
    pub b: N,
}
impl W {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W>) {
        let _a0 = _a0.as_ptr() as *mut W;
        N::constructor_2(&raw mut (*this).a, RvalueRef::bind(&mut (*_a0).a));
        (&raw mut (*this).x).write((*_a0).x);
        N::constructor_2(&raw mut (*this).b, RvalueRef::bind(&mut (*_a0).b));
    }
}
impl Default for W {
    fn default() -> Self {
        unsafe {
            W {
                a: <N>::default(),
                x: 3,
                b: <N>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct P {
    pub __vptr: VPtr<P_VTable>,
    pub a: N,
}
pub struct P_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut P, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut P),
    pub __destroy: unsafe fn(*mut P),
    pub f: unsafe fn(LvalueRef<P>) -> i32,
}
impl P {
    const __VTABLE_0: P_VTable = P_VTable {
        __type: TypeInfo::of::<P>(c"1P"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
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
        f: |__this| unsafe { P::f(LvalueRef::bind(__this.as_ptr() as *mut P)) },
    };
    pub unsafe fn f_virtual(this: LvalueRef<P>) -> i32 {
        let __f = (*(this.as_ptr() as *mut P)).__vptr.get().f;
        __f(this)
    }
}
impl P {
    unsafe fn delete_virtual(__p: *mut P) {
        let __p = __p as *mut P;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl P {
    unsafe fn destroy_virtual(this: LvalueRef<P>) {
        let __p = this.as_ptr() as *mut P;
        let __p = __p as *mut P;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl P {
    pub unsafe fn f(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut P;
        return 1;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&P::__VTABLE_0));
        (&raw mut (*this).a).write(<N>::default());
    }
}
impl Destructible for P {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut P;
        (&raw mut (*this).__vptr).write(VPtr::new(&P::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct Q {
    pub __base: P,
    pub b: N,
}
impl Q {
    const __VTABLE_0: P_VTable = P_VTable {
        __type: TypeInfo::of::<Q>(c"1Q"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Q, __base) as *mut Q;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Q>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Q, __base) as *mut Q;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Q, __base) as *mut Q;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| unsafe {
            Q::f(LvalueRef::bind(
                derived_ptr!(__this.as_ptr() as *mut P, Q, __base) as *mut Q,
            ))
        },
    };
    pub unsafe fn f_virtual(this: LvalueRef<Q>) -> i32 {
        P::f_virtual(LvalueRef::bind(
            base_ptr!(this.as_ptr() as *mut Q, __base) as *mut P
        ))
    }
}
impl Q {
    unsafe fn delete_virtual(__p: *mut Q) {
        let __p = base_ptr!(__p, __base) as *mut P;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Q {
    unsafe fn destroy_virtual(this: LvalueRef<Q>) {
        let __p = this.as_ptr() as *mut Q;
        let __p = base_ptr!(__p, __base) as *mut P;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Q {
    pub unsafe fn f(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Q;
        return 2;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        P::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Q::__VTABLE_0));
        (&raw mut (*this).b).write(<N>::default());
    }
}
impl Destructible for Q {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Q;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Q::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).b));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct R {
    pub __base: Q,
    pub c: N,
}
impl R {
    const __VTABLE_0: P_VTable = P_VTable {
        __type: TypeInfo::of::<R>(c"1R"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, R, __base.__base) as *mut R;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<R>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Q>() {
                return (base_ptr!(__p, __base) as *mut Q).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, R, __base.__base) as *mut R;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, R, __base.__base) as *mut R;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| unsafe {
            Q::f(LvalueRef::bind(
                derived_ptr!(__this.as_ptr() as *mut P, Q, __base) as *mut Q,
            ))
        },
    };
}
impl R {
    unsafe fn delete_virtual(__p: *mut R) {
        let __p = base_ptr!(__p, __base.__base) as *mut P;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl R {
    unsafe fn destroy_virtual(this: LvalueRef<R>) {
        let __p = this.as_ptr() as *mut R;
        let __p = base_ptr!(__p, __base.__base) as *mut P;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl R {
    pub unsafe fn constructor_1(this: *mut Self) {
        Q::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&R::__VTABLE_0));
        (&raw mut (*this).c).write(<N>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Item_unsigned_int_ {
    pub value: u32,
}
impl Item_unsigned_int_ {
    pub unsafe fn ptr(this: LvalueRef<Const<Self>>) -> *const u32 {
        let this = this.as_ptr() as *const Item_unsigned_int_;
        return &(*this).value;
    }
    pub unsafe fn get(this: LvalueRef<Self>, mut out: *mut *const u32) -> bool {
        let this = this.as_ptr() as *mut Item_unsigned_int_;
        (*out) = (&raw mut (*this).value).cast_const();
        return true;
    }
    pub unsafe fn get2(this: LvalueRef<Self>, mut out: *mut *const u32) -> bool {
        let this = this.as_ptr() as *mut Item_unsigned_int_;
        (*out) = (&raw mut (*this).value as *mut u32).cast_const();
        return true;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct Item_W_ {
    pub value: W,
}
impl Item_W_ {
    pub unsafe fn get(this: LvalueRef<Self>, mut out: *mut *const W) -> bool {
        let this = this.as_ptr() as *mut Item_W_;
        (*out) = (&raw mut (*this).value).cast_const();
        return true;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Item_W_>) {
        let _a0 = _a0.as_ptr() as *mut Item_W_;
        W::constructor_3(&raw mut (*this).value, RvalueRef::bind(&mut (*_a0).value));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Item_W_ {
    fn default() -> Self {
        unsafe {
            Item_W_ {
                value: <W>::default(),
            }
        }
    }
}
pub unsafe fn end_0(mut p: *mut W) {
    Destructible::destroy(ReferenceBinding::bind_lvalue(p.postfix_dec()));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut c: i32 = 0;
    let mut w: *mut W =
        (c_malloc((2_usize).wrapping_mul(::std::mem::size_of::<W>() as usize))) as *mut W;
    {
        let __p: *mut W = (w as *mut ::libc::c_void).cast();
        (__p).write(<W>::default());
        __p
    };
    {
        let __p: *mut W = (w.offset((1) as isize) as *mut ::libc::c_void).cast();
        (__p).write(<W>::default());
        __p
    };
    (*w).a.p = {
        (*w.offset((1) as isize)).b.p = {
            (*w.offset((1) as isize)).a.p = &mut c as *mut i32;
            (*w.offset((1) as isize)).a.p
        };
        (*w.offset((1) as isize)).b.p
    };
    end_0(w.offset((1) as isize));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, c);
    Destructible::destroy(ReferenceBinding::bind_lvalue(w));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, c);
    c_free(w as *mut ::libc::c_void);
    let mut m: *mut ::libc::c_void = c_malloc(::std::mem::size_of::<R>());
    let mut p: *mut P = base_ptr!(
        {
            let __p: *mut R = (m).cast();
            R::constructor_1(__p);
            __p
        },
        __base.__base
    ) as *mut P;
    let mut r: *mut R = derived_ptr!(p, R, __base.__base) as *mut R;
    (*r).__base.__base.a.p = {
        (*r).__base.b.p = {
            (*r).c.p = &mut c as *mut i32;
            (*r).c.p
        };
        (*r).__base.b.p
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        P::f_virtual(LvalueRef::bind(&raw mut (*p))),
    );
    P::destroy_virtual(LvalueRef::bind(&raw mut (*p)));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, c);
    c_free(m);
    object!(q, Q::constructor_1());
    q.__base.a.p = &mut c as *mut i32;
    q.b.p = &mut c as *mut i32;
    let mut i: Item_unsigned_int_ = Item_unsigned_int_ { value: 5_u32 };
    let mut u: *const u32 = std::ptr::null();
    let mut v: *const u32 = std::ptr::null();
    Item_unsigned_int_::get(LvalueRef::bind(&raw mut i), &mut u as *mut *const u32);
    Item_unsigned_int_::get2(LvalueRef::bind(&raw mut i), &mut v as *mut *const u32);
    libc::printf(
        c"%u %u %u\n".as_ptr() as *const libc::c_char,
        *u,
        *v,
        *Item_unsigned_int_::ptr(LvalueRef::bind(&raw const i)),
    );
    let mut j: Item_W_ = <Item_W_>::default();
    let _dtor_j = DestroyGuard::new(&raw mut j);
    let mut k: *const W = std::ptr::null();
    Item_W_::get(LvalueRef::bind(&raw mut j), &mut k as *mut *const W);
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (*k).x);
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
