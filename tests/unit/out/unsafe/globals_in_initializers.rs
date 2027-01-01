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
pub struct Obj {
    pub __vptr: VPtr<Obj_VTable>,
    pub n: i32,
}
pub struct Obj_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Obj, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Obj),
    pub __destroy: unsafe fn(*mut Obj),
    pub hi: unsafe fn(LvalueRef<Obj>),
}
impl Obj {
    const __VTABLE_0: Obj_VTable = Obj_VTable {
        __type: TypeInfo::of::<Obj>(c"3Obj"),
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
        hi: |__this| unsafe { Obj::hi(LvalueRef::bind(__this.as_ptr() as *mut Obj)) },
    };
    pub unsafe fn hi_virtual(this: LvalueRef<Obj>) {
        let __f = (*(this.as_ptr() as *mut Obj)).__vptr.get().hi;
        __f(this)
    }
}
impl Obj {
    unsafe fn delete_virtual(__p: *mut Obj) {
        let __p = __p as *mut Obj;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Obj {
    unsafe fn destroy_virtual(this: LvalueRef<Obj>) {
        let __p = this.as_ptr() as *mut Obj;
        let __p = __p as *mut Obj;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Obj {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Obj::__VTABLE_0));
        (&raw mut (*this).n).write(next_1());
        (*std::cell::LazyCell::force_mut(&mut *&raw mut inst_0)) = this;
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut inst_0))).n += 10;
    }
    pub unsafe fn hi(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Obj;
        libc::printf(c"hi %d\n".as_ptr() as *const libc::c_char, (*this).n);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Obj>>) {
        let _a0 = _a0.as_ptr() as *const Obj;
        (&raw mut (*this).__vptr).write(VPtr::new(&Obj::__VTABLE_0));
        (&raw mut (*this).n).write((*_a0).n);
    }
}
impl Destructible for Obj {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Obj;
        (&raw mut (*this).__vptr).write(VPtr::new(&Obj::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub static mut counter_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn next_1() -> i32 {
    return *(*std::cell::LazyCell::force_mut(&mut *&raw mut counter_2)).prefix_inc();
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Reg {
    pub nx: *mut Reg,
    pub id: i32,
}
impl Reg {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).nx).write(*std::cell::LazyCell::force_mut(&mut *&raw mut list_3));
        (&raw mut (*this).id).write(i);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut list_3)) = this;
    }
}
pub static mut inst_0: std::cell::LazyCell<*mut Obj> =
    std::cell::LazyCell::new(|| unsafe { unsafe { <*mut Obj>::zero_init() } });
unsafe fn __init_inst_0() {
    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut inst_0))).write({
        let __p: *mut Obj = Box::leak(Box::new(<Obj>::zero_init()));
        Obj::constructor_1(__p);
        __p
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Self_ {
    pub me: *mut Self_,
    pub v: i32,
}
impl Self_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).me).write(std::ptr::null_mut());
        (&raw mut (*this).v).write(5);
        Self_::set(LvalueRef::bind(this));
    }
}
impl Self_ {
    pub unsafe fn set(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Self_;
        (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut self_4))
            .v
            .postfix_inc();
        (*this).me =
            &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut self_4)) as *mut Self_;
    }
}
pub static mut self_4: std::cell::LazyCell<Box<Self_>> =
    std::cell::LazyCell::new(|| unsafe { Box::new(ZeroInitialization::zero_init()) });
unsafe fn __init_self_4() {
    Self_::constructor_1(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut self_4)));
}
pub static mut list_3: std::cell::LazyCell<*mut Reg> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut r1_5: std::cell::LazyCell<Box<Reg>> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: Box<Reg> = Box::new(ZeroInitialization::zero_init());
        Reg::constructor_1(&raw mut *__v, 1);
        __v
    }
});
pub static mut r2_6: std::cell::LazyCell<Box<Reg>> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: Box<Reg> = Box::new(ZeroInitialization::zero_init());
        Reg::constructor_1(&raw mut *__v, 2);
        __v
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct C1 {
    pub mp: i32,
}
impl C1 {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).mp).write(3);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut gd_7))
            .count
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct D1 {
    pub count: i32,
}
impl D1 {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).count).write(0);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut gc_8)).mp) != (0) {
            libc::printf(c"bad\n".as_ptr() as *const libc::c_char);
        }
    }
}
pub static mut gd_7: std::cell::LazyCell<D1> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: D1 = ZeroInitialization::zero_init();
        D1::constructor_1(&raw mut __v);
        __v
    }
});
pub static mut gc_8: std::cell::LazyCell<C1> =
    std::cell::LazyCell::new(|| unsafe { unsafe { <C1>::zero_init() } });
unsafe fn __init_gc_8() {
    C1::constructor_1(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut gc_8)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    Obj::hi_virtual(LvalueRef::bind(
        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut inst_0))),
    ));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut self_4)).v,
        (((*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut self_4)).me)
            == (&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut self_4))
                as *mut Self_)) as i32,
    );
    {
        let mut r: *mut Reg = *std::cell::LazyCell::force_mut(&mut *&raw mut list_3);
        'loop_: while !(r).is_null() {
            'for_body: {
                libc::printf(c"reg %d\n".as_ptr() as *const libc::c_char, (*r).id);
            }
            r = (*r).nx;
        }
    }
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut gd_7)).count,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut gc_8)).mp,
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const counter_2);
    std::cell::LazyCell::force(&*&raw const inst_0);
    __init_inst_0();
    std::cell::LazyCell::force(&*&raw const self_4);
    __init_self_4();
    std::cell::LazyCell::force(&*&raw const list_3);
    std::cell::LazyCell::force(&*&raw const r1_5);
    std::cell::LazyCell::force(&*&raw const r2_6);
    std::cell::LazyCell::force(&*&raw const gd_7);
    std::cell::LazyCell::force(&*&raw const gc_8);
    __init_gc_8();
}
