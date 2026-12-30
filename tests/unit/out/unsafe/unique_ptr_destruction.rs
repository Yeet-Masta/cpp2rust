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
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct A {
    pub k: i32,
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for A {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut A);
        libc::printf(c"~A%d ".as_ptr() as *const libc::c_char, ((*this).k));
    }
}
impl Default for A {
    fn default() -> Self {
        unsafe { A { k: 1 } }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut p: UniquePtr<A> = UniquePtr::new((Box::leak(Box::<A>::new(<A>::default())) as *mut A));
    let _dtor_p = DestroyGuard::new(&raw mut p);
    let mut q: UniquePtr<A> = UniquePtr::<A>::make(());
    let _dtor_q = DestroyGuard::new(&raw mut q);
    (*(q).get()).k = 2;
    {
        let __p = (q).release();
        UniquePtr::reset((&mut p).bind_lvalue(), __p);
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, ((*(p).get()).k));
    {
        let mut r: Option<Box<[i32]>> = owned_array(
            (Box::leak((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr()),
        );
        let _dtor_r = DestroyGuard::new(&raw mut r);
        (*(r)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add((1_usize))) = 4;
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (*(r)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((1_usize))),
        );
    }
    let mut a: *mut A = libcc2rs::leak_array(Box::leak(
        (0..2_usize).map(|_| <A>::default()).collect::<Box<[A]>>(),
    ));
    {
        let __p = a;
        if !__p.is_null() {
            let __n = libcc2rs::take_array_length(__p);
            for __i in (0..__n).rev() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(__i)));
            }
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(__p, __n)))
        }
    };
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    0
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(), OrphanRuleMarker> for A {
    unsafe fn construct_from(p: *mut Self, __args: ()) {
        let () = __args;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            (__p).write(<Self>::default());
            __p
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
