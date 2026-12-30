extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let u: Value<UniquePtr<u64>> = Rc::new(RefCell::new(UniquePtr::default()));
    let _dtor_u = DestroyGuard::new(&u);
    UniquePtr::reset(
        (u.as_pointer()).bind_lvalue(),
        (Ptr::alloc((3_usize as u64))),
    );
    printf!(b"%zu ", (({ (*u.borrow()).get() }).read()));
    let mut p: Ptr<usize> = Ptr::alloc(4_usize);
    UniquePtr::reset(
        (u.as_pointer()).bind_lvalue(),
        ((p).reinterpret_cast::<u64>()),
    );
    printf!(b"%zu ", (({ (*u.borrow()).get() }).read()));
    let v: Value<UniquePtr<u64>> =
        Rc::new(RefCell::new(UniquePtr::new((Ptr::alloc((5_usize as u64))))));
    let _dtor_v = DestroyGuard::new(&v);
    printf!(b"%zu ", (({ (*v.borrow()).get() }).read()));
    let s: Value<SharedPtr<u64>> = Rc::new(RefCell::new(
        SharedPtr::<u64>::new((Ptr::alloc((6_usize as u64)))).cast::<u64>(),
    ));
    let _dtor_s = DestroyGuard::new(&s);
    SharedPtr::assign(
        (s.as_pointer()).bind_lvalue(),
        SharedPtr::<u64>::new((Ptr::alloc((7_usize as u64)))).cast::<u64>(),
    );
    printf!(
        b"%zu %ld\n",
        (({ (*s.borrow()).get() }).read()),
        (*s.borrow()).use_count()
    );
    let mut r: Ptr<usize> = ({ (*v.borrow_mut()).release() }).reinterpret_cast::<usize>();
    printf!(b"%zu\n", (r.read()));
    r.delete();
    0
}
pub fn __cpp2rust_init_globals() {}
