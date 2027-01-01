extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct W {
    #[offset(0)]
    #[byte_size(8)]
    pub b_: Ptr<i32>,
    #[offset(8)]
    pub n_: i32,
    #[offset(12)]
    pub own_: bool,
}
impl W {
    pub fn constructor_1(this: Ptr<Self>, mut n: i32) {
        W::constructor_2(this.clone(), n, storage_0.with(|v| v.decay()));
        field!(this, own_).write(true);
    }
    pub fn constructor_2(this: Ptr<Self>, mut n: i32, mut b: Ptr<i32>) {
        field!(this, b_).write(Ptr::<i32>::null());
        field!(this, n_).write(0);
        field!(this, own_).write(false);
        field!(this, b_).write((b).clone());
        field!(this, n_).write(n);
        field!(this, own_).write(false);
    }
}
thread_local!(
    pub static storage_0: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4])));
);
impl W {}
impl W {}
impl Destructible for W {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~W %d\n", (field!(this, own_).read() as i32));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(w, W::constructor_1(3));
    printf!(
        b"%d %d %d\n",
        { (*w.borrow()).n_ },
        ({ (*w.borrow()).own_ } as i32),
        (elem!({ (*w.borrow()).b_.clone() }, 2).read())
    );
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = storage_0.with(|_| ());
}
