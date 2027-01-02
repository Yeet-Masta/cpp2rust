#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut destroyed_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)).postfix_inc();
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
pub unsafe fn test_1() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    {
        object!(v, CxxVector<Counted>, |v| Constructor::construct(
            v,
            (3_usize,)
        ));
        assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (0));
    }
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (3));
}
pub unsafe fn test_2() {
    {
        object!(h, Holder, |h| {
            Constructor::construct(&raw mut (*h).items, (2_usize,));
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    }
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (2));
}
pub unsafe fn test_3() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    let mut p: *mut CxxVector<Counted> = {
        let __p: *mut CxxVector<Counted> = Box::leak(Box::new(<CxxVector<Counted>>::zero_init()));
        Constructor::construct(__p, (4_usize,));
        __p
    };
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (0));
    Destructible::destroy(ReferenceBinding::bind_lvalue(p));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (4));
    c_free(p as *mut ::libc::c_void);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1();
    test_2();
    test_3();
    return 0;
}
pub unsafe fn allocator_allocate_4(
    self_: LvalueRef<CxxAllocator<Counted>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Counted {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Counted>;
    return <CxxAllocator<Counted> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_5(_a0: LvalueRef<Const<CxxAllocator<Counted>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Counted>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Counted>() as u64) as usize;
}
pub unsafe fn allocator_construct_6(
    _a0: LvalueRef<CxxAllocator<Counted>>,
    mut object: *mut Counted,
    args: LvalueRef<Const<Counted>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Counted>;
    let args = args.as_ptr() as *const Counted;
    {
        let __p: *mut Counted = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_7(
    _a0: LvalueRef<CxxAllocator<Counted>>,
    mut object: *mut Counted,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Counted>;
    {
        let __p: *mut Counted = (object as *mut ::libc::c_void).cast();
        (__p).write(<Counted>::default());
        __p
    };
}
pub unsafe fn allocator_construct_8(
    _a0: LvalueRef<CxxAllocator<Counted>>,
    mut object: *mut Counted,
    args: RvalueRef<Counted>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Counted>;
    let args = args.as_ptr() as *mut Counted;
    {
        let __p: *mut Counted = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_destroy_9(_a0: LvalueRef<CxxAllocator<Counted>>, mut object: *mut Counted) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Counted>;
    <Counted as Destructible>::destroy(LvalueRef::bind(&raw mut (*object)));
}
pub unsafe fn allocator_operator_EqualEqual_10(
    _a0: LvalueRef<Const<CxxAllocator<Counted>>>,
    _a1: LvalueRef<Const<CxxAllocator<Counted>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Counted>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Counted>;
    return true;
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
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const destroyed_0);
}
