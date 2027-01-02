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
pub struct std_exception {
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_exception, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_exception),
    pub __destroy: unsafe fn(*mut std_exception),
    pub what: unsafe fn(LvalueRef<Const<std_exception>>) -> *const libc::c_char,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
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
        what: |__this| unsafe {
            std_exception::what(LvalueRef::bind(__this.as_ptr() as *const std_exception))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_ptr() as *mut std_exception;
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.as_ptr() as *const std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_exception;
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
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
pub struct std_bad_alloc {
    pub __base: std_exception,
}
impl std_bad_alloc {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_alloc>(c"St9bad_alloc"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_alloc::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_alloc,
                __base
            ) as *const std_bad_alloc))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_alloc,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_alloc {
    unsafe fn delete_virtual(__p: *mut std_bad_alloc) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = this.as_ptr() as *mut std_bad_alloc;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_alloc;
        return c"std::bad_alloc".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_alloc>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_alloc;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_alloc>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_alloc;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_array_new_length {
    pub __base: std_bad_alloc,
}
impl std_bad_array_new_length {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_array_new_length>(c"St20bad_array_new_length"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_array_new_length>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return (base_ptr!(__p, __base) as *mut std_bad_alloc).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_array_new_length::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_array_new_length,
                __base.__base
            )
                as *const std_bad_array_new_length))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_array_new_length>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_array_new_length,
            __base.__base
        ) as *const std_exception))
    }
}
impl std_bad_array_new_length {
    unsafe fn delete_virtual(__p: *mut std_bad_array_new_length) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_array_new_length>) {
        let __p = this.as_ptr() as *mut std_bad_array_new_length;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_array_new_length;
        return c"std::bad_array_new_length".as_ptr();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_bad_alloc::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_array_new_length>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_array_new_length;
        std_bad_alloc::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_array_new_length>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_array_new_length;
        std_bad_alloc::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
}
pub static mut copies_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct X {
    pub i: i32,
}
impl X {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<X>>) {
        let o = o.as_ptr() as *const X;
        (&raw mut (*this).i).write((*o).i);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, mut n: i32) {
        (&raw mut (*this).i).write(n);
    }
}
impl Destructible for X {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut X;
    }
}
impl Default for X {
    fn default() -> Self {
        unsafe { X { i: 0 } }
    }
}
pub unsafe fn one_1(__return: *mut X) {
    let x: *mut X = __return as *mut X;
    X::constructor_3(__return, 1);
    let _returned_x = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    _returned_x.release();
    return;
}
pub unsafe fn two_2(__return: *mut X, mut b: bool) {
    let x: *mut X = __return as *mut X;
    X::constructor_3(__return, 2);
    let _returned_x = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    if b {
        _returned_x.release();
        return;
    }
    (*x).i = 3;
    _returned_x.release();
    return;
}
pub unsafe fn three_3(__return: *mut X) {
    let t: *mut X = __return as *mut X;
    X::constructor_3(__return, 4);
    let _returned_t = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    (*t).i.postfix_inc();
    _returned_t.release();
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Agg {
    pub a: X,
    pub b: X,
}
impl Agg {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Agg>>) {
        let _a0 = _a0.as_ptr() as *const Agg;
        X::constructor_2(&raw mut (*this).a, LvalueRef::bind(&(*_a0).a));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
            }
        });
        X::constructor_2(&raw mut (*this).b, LvalueRef::bind(&(*_a0).b));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).b));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Agg>) {
        let _a0 = _a0.as_ptr() as *mut Agg;
        X::constructor_2(&raw mut (*this).a, LvalueRef::bind(&(*_a0).a));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
            }
        });
        X::constructor_2(&raw mut (*this).b, LvalueRef::bind(&(*_a0).b));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).b));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Agg {
    fn default() -> Self {
        unsafe {
            Agg {
                a: <X>::default(),
                b: <X>::default(),
            }
        }
    }
}
pub unsafe fn agg_4(__return: *mut Agg) {
    let r: *mut Agg = __return as *mut Agg;
    {
        X::constructor_3(&raw mut (*__return).a, 1);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __field = &raw mut (*__return).a;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
            }
        });
        X::constructor_3(&raw mut (*__return).b, 2);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __field = &raw mut (*__return).b;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
            }
        });
    };
    let _returned_r = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    _returned_r.release();
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Self_ {
    pub self_: *mut Self_,
}
impl Self_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).self_).write(this);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Self_>>) {
        let _a0 = _a0.as_ptr() as *const Self_;
        (&raw mut (*this).self_).write(this);
    }
    pub unsafe fn ok(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const Self_;
        return (((*this).self_).cast_const()) == (this);
    }
}
pub unsafe fn make_5(__return: *mut Self_) {
    let s: *mut Self_ = __return as *mut Self_;
    Self_::constructor_1(__return);
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Holder {
    pub s: Self_,
    pub n: i32,
}
impl Holder {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Holder>>) {
        let _a0 = _a0.as_ptr() as *const Holder;
        Self_::constructor_2(&raw mut (*this).s, LvalueRef::bind(&(*_a0).s));
        (&raw mut (*this).n).write((*_a0).n);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_ptr() as *mut Holder;
        Self_::constructor_2(&raw mut (*this).s, LvalueRef::bind(&(*_a0).s));
        (&raw mut (*this).n).write((*_a0).n);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Self_::constructor_1(&raw mut (*this).s);
        (&raw mut (*this).n).write(0_i32);
    }
}
pub unsafe fn hold_6(__return: *mut Holder) {
    {
        Self_::constructor_1(&raw mut (*__return).s);
        (&raw mut (*__return).n).write(1);
    };
    return;
}
pub unsafe fn ok_7(h: LvalueRef<Const<Holder>>) -> bool {
    let h = h.as_ptr() as *const Holder;
    return Self_::ok(LvalueRef::bind(&raw const (*h).s));
}
pub unsafe fn take_8(h: ParameterObject<Holder>) -> bool {
    let h = h.as_ptr() as *mut Holder;
    return Self_::ok(LvalueRef::bind(&raw const (*h).s));
}
pub unsafe fn which_9(mut n: i32) -> i32 {
    return if false { n } else { -n };
}
pub static mut g1_10: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 as i32 });
pub static mut g2_11: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 as i32 });
pub static mut g3_12: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 3 as i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Cov {
    pub __vptr: VPtr<Cov_VTable>,
}
pub struct Cov_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Cov, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Cov),
    pub __destroy: unsafe fn(*mut Cov),
    pub clone: unsafe fn(LvalueRef<Const<Cov>>) -> *mut Cov,
    pub id: unsafe fn(LvalueRef<Const<Cov>>) -> i32,
}
impl Cov {
    const __VTABLE_0: Cov_VTable = Cov_VTable {
        __type: TypeInfo::of::<Cov>(c"3Cov"),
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
        clone: |__this| unsafe { Cov::clone(LvalueRef::bind(__this.as_ptr() as *const Cov)) },
        id: |__this| unsafe { Cov::id(LvalueRef::bind(__this.as_ptr() as *const Cov)) },
    };
    pub unsafe fn clone_virtual(this: LvalueRef<Const<Cov>>) -> *mut Cov {
        let __f = (*(this.as_ptr() as *const Cov)).__vptr.get().clone;
        __f(this)
    }
    pub unsafe fn id_virtual(this: LvalueRef<Const<Cov>>) -> i32 {
        let __f = (*(this.as_ptr() as *const Cov)).__vptr.get().id;
        __f(this)
    }
}
impl Cov {
    unsafe fn delete_virtual(__p: *mut Cov) {
        let __p = __p as *mut Cov;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Cov {
    unsafe fn destroy_virtual(this: LvalueRef<Cov>) {
        let __p = this.as_ptr() as *mut Cov;
        let __p = __p as *mut Cov;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Cov {
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut Cov {
        let this = this.as_ptr() as *const Cov;
        return {
            let __p: *mut Cov = Box::leak(Box::new(<Cov>::zero_init()));
            Cov::constructor_2(__p, LvalueRef::bind(&(*this)));
            __p
        };
    }
    pub unsafe fn id(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Cov;
        return 1;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Cov::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Cov>>) {
        let _a0 = _a0.as_ptr() as *const Cov;
        (&raw mut (*this).__vptr).write(VPtr::new(&Cov::__VTABLE_0));
    }
}
impl Destructible for Cov {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Cov;
        (&raw mut (*this).__vptr).write(VPtr::new(&Cov::__VTABLE_0));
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
pub struct Other {
    pub __vptr: VPtr<Other_VTable>,
}
pub struct Other_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Other, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Other),
    pub __destroy: unsafe fn(*mut Other),
    pub o: unsafe fn(LvalueRef<Const<Other>>) -> i32,
}
impl Other {
    const __VTABLE_0: Other_VTable = Other_VTable {
        __type: TypeInfo::of::<Other>(c"5Other"),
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
        o: |__this| unsafe { Other::o(LvalueRef::bind(__this.as_ptr() as *const Other)) },
    };
    pub unsafe fn o_virtual(this: LvalueRef<Const<Other>>) -> i32 {
        let __f = (*(this.as_ptr() as *const Other)).__vptr.get().o;
        __f(this)
    }
}
impl Other {
    unsafe fn delete_virtual(__p: *mut Other) {
        let __p = __p as *mut Other;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Other {
    unsafe fn destroy_virtual(this: LvalueRef<Other>) {
        let __p = this.as_ptr() as *mut Other;
        let __p = __p as *mut Other;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Other {
    pub unsafe fn o(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Other;
        return 9;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Other>>) {
        let _a0 = _a0.as_ptr() as *const Other;
        (&raw mut (*this).__vptr).write(VPtr::new(&Other::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Other::__VTABLE_0));
    }
}
impl Destructible for Other {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Other;
        (&raw mut (*this).__vptr).write(VPtr::new(&Other::__VTABLE_0));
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
pub struct Der {
    pub __base: Other,
    pub __base_1: Cov,
}
impl Der {
    const __VTABLE_0: Other_VTable = Other_VTable {
        __type: TypeInfo::of::<Der>(c"3Der"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Der, __base) as *mut Der;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Der>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Cov>() {
                return (base_ptr!(__p, __base_1) as *mut Cov).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Der, __base) as *mut Der;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Der, __base) as *mut Der;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        o: |__this| unsafe { Other::o(LvalueRef::bind(__this.as_ptr() as *const Other)) },
    };
    const __VTABLE_1: Cov_VTable = Cov_VTable {
        __type: TypeInfo::of::<Der>(c"3Der"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Der, __base_1) as *mut Der;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Der>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Other>() {
                return (base_ptr!(__p, __base) as *mut Other).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Der, __base_1) as *mut Der;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Der, __base_1) as *mut Der;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this| unsafe {
            let __r = Der::clone(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const Cov,
                Der,
                __base_1
            ) as *const Der));
            base_ptr!(__r, __base_1) as *mut Cov
        },
        id: |__this| unsafe {
            Der::id(LvalueRef::bind(
                derived_ptr!(__this.as_ptr() as *const Cov, Der, __base_1) as *const Der,
            ))
        },
    };
    pub unsafe fn clone_virtual(this: LvalueRef<Const<Der>>) -> *mut Der {
        let __r = Cov::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const Der,
            __base_1
        ) as *const Cov));
        derived_ptr!(__r, Der, __base_1) as *mut Der
    }
    pub unsafe fn id_virtual(this: LvalueRef<Const<Der>>) -> i32 {
        Cov::id_virtual(LvalueRef::bind(
            base_ptr!(this.as_ptr() as *const Der, __base_1) as *const Cov,
        ))
    }
}
impl Der {
    unsafe fn delete_virtual(__p: *mut Der) {
        let __p = base_ptr!(__p, __base) as *mut Other;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Der {
    unsafe fn destroy_virtual(this: LvalueRef<Der>) {
        let __p = this.as_ptr() as *mut Der;
        let __p = base_ptr!(__p, __base) as *mut Other;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Der {
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut Der {
        let this = this.as_ptr() as *const Der;
        return {
            let __p: *mut Der = Box::leak(Box::new(<Der>::zero_init()));
            Der::constructor_2(__p, LvalueRef::bind(&(*this)));
            __p
        };
    }
    pub unsafe fn id(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Der;
        return 2;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Der>>) {
        let _a0 = _a0.as_ptr() as *const Der;
        Other::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        Cov::constructor_2(&raw mut (*this).__base_1, LvalueRef::bind(&(*_a0).__base_1));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Der::__VTABLE_0));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&Der::__VTABLE_1));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Der>) {
        let _a0 = _a0.as_ptr() as *mut Der;
        Other::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        Cov::constructor_2(
            &raw mut (*this).__base_1,
            LvalueRef::bind(&mut (*_a0).__base_1),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Der::__VTABLE_0));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&Der::__VTABLE_1));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Other::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        Cov::constructor_1(&raw mut (*this).__base_1);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Der::__VTABLE_0));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&Der::__VTABLE_1));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct VB {
    pub __vptr: VPtr<VB_VTable>,
    pub v: i32,
}
pub struct VB_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut VB, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut VB),
    pub __destroy: unsafe fn(*mut VB),
    pub me: unsafe fn(LvalueRef<VB>) -> *mut VB,
}
impl VB {
    const __VTABLE_0: VB_VTable = VB_VTable {
        __type: TypeInfo::of::<VB>(c"2VB"),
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
        me: |__this| unsafe { VB::me(LvalueRef::bind(__this.as_ptr() as *mut VB)) },
    };
    pub unsafe fn me_virtual(this: LvalueRef<VB>) -> *mut VB {
        let __f = (*(this.as_ptr() as *mut VB)).__vptr.get().me;
        __f(this)
    }
}
impl VB {
    unsafe fn delete_virtual(__p: *mut VB) {
        let __p = __p as *mut VB;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl VB {
    unsafe fn destroy_virtual(this: LvalueRef<VB>) {
        let __p = this.as_ptr() as *mut VB;
        let __p = __p as *mut VB;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl VB {
    pub unsafe fn me(this: LvalueRef<Self>) -> *mut VB {
        let this = this.as_ptr() as *mut VB;
        return this;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<VB>>) {
        let _a0 = _a0.as_ptr() as *const VB;
        (&raw mut (*this).__vptr).write(VPtr::new(&VB::__VTABLE_0));
        (&raw mut (*this).v).write((*_a0).v);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&VB::__VTABLE_0));
        (&raw mut (*this).v).write(5);
    }
}
impl Destructible for VB {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut VB;
        (&raw mut (*this).__vptr).write(VPtr::new(&VB::__VTABLE_0));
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
pub struct VD {
    #[not_assigned]
    pub __vbase_ptr: *mut VB,
    pub __vbase: VirtualBase<VB>,
    pub __vptr: VPtr<VD_VTable>,
    pub d: i32,
}
pub struct VD_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut VD, ::std::any::TypeId) -> *mut (),
    pub me: unsafe fn(LvalueRef<VD>) -> *mut VD,
}
impl VD {
    const __VTABLE_0: VB_VTable = VB_VTable {
        __type: TypeInfo::of::<VD>(c"2VD"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<VB>::owner(__this as *mut _) as *mut VD;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<VD>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<VB>::owner(__this as *mut _) as *mut VD;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<VB>::owner(__this as *mut _) as *mut VD;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        me: |__this| unsafe {
            let __r = VD::me(LvalueRef::bind(VirtualBase::<VB>::owner(
                (__this.as_ptr() as *mut VB) as *mut _,
            ) as *mut VD));
            virtual_base_ptr!(__r, __vbase_ptr) as *mut VB
        },
    };
    const __VTABLE_1: VD_VTable = VD_VTable {
        __type: TypeInfo::of::<VD>(c"2VD"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        me: |__this| unsafe { VD::me(LvalueRef::bind(__this.as_ptr() as *mut VD)) },
    };
    pub unsafe fn me_virtual(this: LvalueRef<VD>) -> *mut VD {
        let __f = (*(this.as_ptr() as *mut VD)).__vptr.get().me;
        __f(this)
    }
}
impl VD {
    unsafe fn delete_virtual(__p: *mut VD) {
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut VB;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl VD {
    unsafe fn destroy_virtual(this: LvalueRef<VD>) {
        let __p = this.as_ptr() as *mut VD;
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut VB;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl VD {
    pub unsafe fn me(this: LvalueRef<Self>) -> *mut VD {
        let this = this.as_ptr() as *mut VD;
        return this;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<VD>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<VD>>) {
        let _a0 = _a0.as_ptr() as *const VD;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            VB::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&VD::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&VD::__VTABLE_1));
        (&raw mut (*this).d).write((*_a0).d);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<VD>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<VD>) {
        let _a0 = _a0.as_ptr() as *mut VD;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            VB::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&VD::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&VD::__VTABLE_1));
        (&raw mut (*this).d).write((*_a0).d);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            VB::constructor_1((*this).__vbase_ptr);
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&VD::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&VD::__VTABLE_1));
        (&raw mut (*this).d).write(6);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct VE {
    #[not_assigned]
    pub __vbase_ptr: *mut VB,
    #[not_assigned]
    pub __vbase: VirtualBase<VB>,
    pub __base: Other,
    pub __base_1: VD,
    pub e: i32,
}
impl VE {
    const __VTABLE_0: VB_VTable = VB_VTable {
        __type: TypeInfo::of::<VE>(c"2VE"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<VB>::owner(__this as *mut _) as *mut VE;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<VE>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Other>() {
                return (base_ptr!(__p, __base) as *mut Other).cast();
            }
            if __type == ::std::any::TypeId::of::<VD>() {
                return (base_ptr!(__p, __base_1) as *mut VD).cast();
            }
            if __type == ::std::any::TypeId::of::<(VD, VE)>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<(VD, Other)>() {
                return (base_ptr!(__p, __base) as *mut Other).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<VB>::owner(__this as *mut _) as *mut VE;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<VB>::owner(__this as *mut _) as *mut VE;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        me: |__this| unsafe {
            let __r = VE::me(LvalueRef::bind(VirtualBase::<VB>::owner(
                (__this.as_ptr() as *mut VB) as *mut _,
            ) as *mut VE));
            virtual_base_ptr!(__r, __vbase_ptr) as *mut VB
        },
    };
    const __VTABLE_1: Other_VTable = Other_VTable {
        __type: TypeInfo::of::<VE>(c"2VE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, VE, __base) as *mut VE;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<VE>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<VD>() {
                return (base_ptr!(__p, __base_1) as *mut VD).cast();
            }
            if __type == ::std::any::TypeId::of::<VB>() {
                return (virtual_base_ptr!(__p, __vbase_ptr) as *mut VB).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, VE, __base) as *mut VE;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, VE, __base) as *mut VE;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        o: |__this| unsafe { Other::o(LvalueRef::bind(__this.as_ptr() as *const Other)) },
    };
    const __VTABLE_2: VD_VTable = VD_VTable {
        __type: TypeInfo::of::<VE>(c"2VE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, VE, __base_1) as *mut VE;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<VE>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Other>() {
                return (base_ptr!(__p, __base) as *mut Other).cast();
            }
            ::core::ptr::null_mut()
        },
        me: |__this| unsafe {
            let __r = VE::me(LvalueRef::bind(
                derived_ptr!(__this.as_ptr() as *mut VD, VE, __base_1) as *mut VE,
            ));
            base_ptr!(__r, __base_1) as *mut VD
        },
    };
    pub unsafe fn me_virtual(this: LvalueRef<VE>) -> *mut VE {
        let __r = VD::me_virtual(LvalueRef::bind(
            base_ptr!(this.as_ptr() as *mut VE, __base_1) as *mut VD,
        ));
        derived_ptr!(__r, VE, __base_1) as *mut VE
    }
}
impl VE {
    unsafe fn delete_virtual(__p: *mut VE) {
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut VB;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl VE {
    unsafe fn destroy_virtual(this: LvalueRef<VE>) {
        let __p = this.as_ptr() as *mut VE;
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut VB;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl VE {
    pub unsafe fn me(this: LvalueRef<Self>) -> *mut VE {
        let this = this.as_ptr() as *mut VE;
        return this;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<VE>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(this: *mut Self, __complete: bool, _a0: LvalueRef<Const<VE>>) {
        let _a0 = _a0.as_ptr() as *const VE;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            VB::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        Other::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        VD::constructor_2_base(
            &raw mut (*this).__base_1,
            false,
            LvalueRef::bind(&(*_a0).__base_1),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&VE::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&VE::__VTABLE_1));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&VE::__VTABLE_2));
        (&raw mut (*this).e).write((*_a0).e);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<VE>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<VE>) {
        let _a0 = _a0.as_ptr() as *mut VE;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            VB::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        Other::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        VD::constructor_3_base(
            &raw mut (*this).__base_1,
            false,
            RvalueRef::bind(&mut (*_a0).__base_1),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&VE::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&VE::__VTABLE_1));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&VE::__VTABLE_2));
        (&raw mut (*this).e).write((*_a0).e);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            VB::constructor_1((*this).__vbase_ptr);
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        Other::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        VD::constructor_1_base(&raw mut (*this).__base_1, false);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&VE::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&VE::__VTABLE_1));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&VE::__VTABLE_2));
        (&raw mut (*this).e).write(7);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, X, |a| one_1(a,));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        a.i,
        *std::cell::LazyCell::force_mut(&mut *&raw mut copies_0),
    );
    object!(b, X, |b| two_2(b, true,));
    object!(c, X, |c| two_2(c, false,));
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        b.i,
        c.i,
        *std::cell::LazyCell::force_mut(&mut *&raw mut copies_0),
    );
    object!(d, X, |d| three_3(d,));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        d.i,
        *std::cell::LazyCell::force_mut(&mut *&raw mut copies_0),
    );
    object!(e, Agg, |e| agg_4(e,));
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        e.a.i,
        e.b.i,
        *std::cell::LazyCell::force_mut(&mut *&raw mut copies_0),
    );
    object!(s, Self_, |s| make_5(s,));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        Self_::ok(LvalueRef::bind(&raw const s)) as i32,
    );
    object!(h, Holder, |h| hold_6(h,));
    {
        temporary!(__tmp_0: Holder = ZeroInitialization::zero_init());
        temporary!(__tmp_1: Holder = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            ok_7(LvalueRef::bind(&h)) as i32,
            ({
                temporary!(__tmp_0, hold_6(&raw mut __tmp_0,));
                ok_7(LvalueRef::bind(&mut __tmp_0))
            }) as i32,
            ({
                temporary!(__tmp_1, hold_6(&raw mut __tmp_1,));
                take_8(ParameterObject::bind(&mut __tmp_1))
            }) as i32,
        )
    };
    let l1: i32 = 4 as i32;
    let mut l2: i32 = which_9(5);
    let mut arr: [i32; 3] = [0_i32; 3];
    libc::printf(
        c"%d %d %d %d %d %d %zu\n".as_ptr() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut g1_10),
        *std::cell::LazyCell::force_mut(&mut *&raw mut g2_11),
        *std::cell::LazyCell::force_mut(&mut *&raw mut g3_12),
        l1,
        l2,
        *std::cell::LazyCell::force_mut(&mut *&raw mut l3_13),
        (::std::mem::size_of::<[i32; 3]>() as usize)
            .wrapping_div(::std::mem::size_of::<i32>() as usize),
    );
    object!(der, Der::constructor_1());
    let mut cov: *mut Cov = &mut der.__base_1 as *mut Cov;
    let mut cl: *mut Cov = Cov::clone_virtual(LvalueRef::bind(&raw const (*(cov).cast_const())));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        Cov::id_virtual(LvalueRef::bind(&raw const (*(cl).cast_const()))),
    );
    {
        let __p = cl;
        if !__p.is_null() {
            let __p = __p as *mut Cov;
            let __f = (*__p).__vptr.get().__delete;
            __f(__p);
        }
    };
    object!(ve, VE::constructor_1());
    let mut vb: *mut VB = &mut (*ve.__vbase_ptr) as *mut VB;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((VB::me_virtual(LvalueRef::bind(&raw mut (*vb)))) == (vb)) as i32,
        (*VB::me_virtual(LvalueRef::bind(&raw mut (*vb)))).v,
    );
    let mut vd: *mut VD = &mut ve.__base_1 as *mut VD;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((VD::me_virtual(LvalueRef::bind(&raw mut (*vd)))) == (vd)) as i32,
        (*VD::me_virtual(LvalueRef::bind(&raw mut (*vd)))).d,
    );
    let mut n: i32 = -1_i32;
    match ::libcc2rs::catch::<()>(&["St9bad_alloc"], || unsafe {
        let mut p: *mut i32 = Box::leak(
            (0..checked_array_size_14(n as usize))
                .map(|_| 0_i32)
                .collect::<Box<[i32]>>(),
        )
        .as_mut_ptr();
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<i32>(),
                )))
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                libc::puts(c"bad".as_ptr());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    return 0;
}
static mut l3_13: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 6 as i32 });
pub unsafe fn throwing___throw_bad_alloc_15() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_alloc = Box::leak(Box::new(<std_bad_alloc>::zero_init()));
            std_bad_alloc::constructor_1(__p);
            __p
        },
        "std::bad_alloc",
        [
            ("St9bad_alloc", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn throwing___throw_bad_array_new_length_16() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_array_new_length =
                Box::leak(Box::new(<std_bad_array_new_length>::zero_init()));
            std_bad_array_new_length::constructor_1(__p);
            __p
        },
        "std::bad_array_new_length",
        [
            ("St20bad_array_new_length", |__p| Box::new(__p)),
            ("St9bad_alloc", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_bad_alloc)
            }),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn checked_array_size_14(mut n: usize) -> usize {
    if (n) > (((-1_i32 as usize) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize)
    {
        throwing___throw_bad_array_new_length_16();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<i32>() as u64)) >> (47)) != (0_u64) {
        throwing___throw_bad_alloc_15();
    }
    return n;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
    std::cell::LazyCell::force(&*&raw const g1_10);
    std::cell::LazyCell::force(&*&raw const g2_11);
    std::cell::LazyCell::force(&*&raw const g3_12);
}
