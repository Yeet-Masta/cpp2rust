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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct List_int__Iter {
    #[offset(0)]
    #[byte_size(8)]
    list_: Ptr<List_int_>,
    #[offset(8)]
    n_: i32,
}
impl List_int__Iter {
    pub fn constructor_1(this: Ptr<Self>, mut l: Ptr<List_int_>) {
        field!(this, list_).write((l).clone());
        field!(this, n_).write(3);
    }
    pub fn n(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, n_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct List_int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Simple_int__Iter {
    #[offset(0)]
    pub n_: i32,
}
impl Simple_int__Iter {
    pub fn constructor_1(this: Ptr<Self>, mut l: i32) {
        field!(this, n_).write(l);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Simple_int_ {
    #[offset(0)]
    pub a: i32,
}
impl Simple_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Simple_int_ {
    fn default() -> Self {
        { Simple_int_ { a: 2 } }
    }
}
impl Box_int_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut u: f64, mut n: i32) {
        field!(this, k).write(((u as i32) + n));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Box_int_ {
    #[offset(0)]
    pub k: i32,
}
impl Box_int_ {
    pub fn constructor_1(this: Ptr<Self>, mut k: i32) {
        field!(this, k).write(k);
    }
}
impl Destructible for Box_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~%d\n", field!(this, k).read());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(b, Box_int_::constructor_1(1));
    object!(c, Box_int_::constructor_2_1(2.5_f64, 3));
    let l: Value<List_int_> = Rc::new(RefCell::new(<List_int_>::default()));
    object!(it, List_int__Iter::constructor_1((l.as_pointer())));
    let mut s: Simple_int_ = <Simple_int_>::default();
    object!(i, Simple_int__Iter::constructor_1(4));
    printf!(
        b"%d %d %d\n",
        ({ List_int__Iter::n(LvalueRef::bind(it.as_pointer()),) }),
        s.a,
        { (*i.borrow()).n_ }
    );
    0
}
pub fn __cpp2rust_init_globals() {}
