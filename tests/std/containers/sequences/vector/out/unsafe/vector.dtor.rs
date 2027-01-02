#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub static mut destroyed_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Counted {
    pub v: i32,
}
impl Destructible for Counted {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Counted;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_1)).postfix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Holder {
    pub items: CxxVector<Counted>,
}
impl Holder {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_ptr() as *mut Holder;
        Constructor::construct(&raw mut (*this).items, ((&mut (*_a0).items).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).items, ());
    }
}
pub unsafe fn test_2() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_1)) = 0;
    {
        object!(v, CxxVector<Counted>, |v| Constructor::construct(
            v,
            (3_usize,)
        ));
        assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_1)) == (0));
    }
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_1)) == (3));
}
pub unsafe fn test_3() {
    {
        object!(h, Holder, |h| {
            Constructor::construct(&raw mut (*h).items, (2_usize,));
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_1)) = 0;
    }
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_1)) == (2));
}
pub unsafe fn test_4() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_1)) = 0;
    let mut p: *mut CxxVector<Counted> = {
        let __p: *mut CxxVector<Counted> = Box::leak(Box::new(<CxxVector<Counted>>::zero_init()));
        Constructor::construct(__p, (4_usize,));
        __p
    };
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_1)) == (0));
    Destructible::destroy(ReferenceBinding::bind_lvalue(p));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_1)) == (4));
    c_free(p as *mut ::libc::c_void);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_2();
    test_3();
    test_4();
    return 0;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Counted {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<()> for Counted {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Counted {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write((*args).clone());
    }
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const destroyed_1);
}
