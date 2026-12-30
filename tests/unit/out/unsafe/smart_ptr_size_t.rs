#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut u: UniquePtr<u64> = UniquePtr::default();
    let _dtor_u = DestroyGuard::new(&raw mut u);
    UniquePtr::reset(
        (&mut u).bind_lvalue(),
        (Box::leak(Box::new((3_usize as u64))) as *mut u64),
    );
    libc::printf(c"%zu ".as_ptr() as *const libc::c_char, (*(u).get()));
    let mut p: *mut usize = (Box::leak(Box::new(4_usize)) as *mut usize);
    UniquePtr::reset((&mut u).bind_lvalue(), ((p as *mut usize).cast::<u64>()));
    libc::printf(c"%zu ".as_ptr() as *const libc::c_char, (*(u).get()));
    let mut v: UniquePtr<u64> = UniquePtr::new((Box::leak(Box::new((5_usize as u64))) as *mut u64));
    let _dtor_v = DestroyGuard::new(&raw mut v);
    libc::printf(c"%zu ".as_ptr() as *const libc::c_char, (*(v).get()));
    let mut s: SharedPtr<u64> =
        SharedPtr::<u64>::new((Box::leak(Box::new((6_usize as u64))) as *mut u64)).cast::<u64>();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    SharedPtr::assign(
        (&mut s).bind_lvalue(),
        SharedPtr::<u64>::new((Box::leak(Box::new((7_usize as u64))) as *mut u64)).cast::<u64>(),
    );
    libc::printf(
        c"%zu %ld\n".as_ptr() as *const libc::c_char,
        (*(s).get()),
        ((s).use_count()),
    );
    let mut r: *mut usize = ((v).release() as *mut u64).cast::<usize>();
    libc::printf(c"%zu\n".as_ptr() as *const libc::c_char, (*r));
    {
        let __p = r;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
