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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct C {
    #[offset(0)]
    pub v: i32,
}
impl C {
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, v).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct A {
    #[offset(0)]
    pub n: i32,
    #[offset(4)]
    #[byte_size(4)]
    #[array_len(1)]
    pub a: Box<[i32]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct B {
    #[offset(0)]
    pub n: i32,
    #[offset(4)]
    #[byte_size(4)]
    #[array_len(1)]
    pub a: Box<[C]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct D_C_ {
    #[offset(0)]
    pub n: i32,
    #[offset(4)]
    #[byte_size(4)]
    #[array_len(1)]
    pub a: Box<[C]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct D_int_ {
    #[offset(0)]
    pub n: i32,
    #[offset(4)]
    #[byte_size(4)]
    #[array_len(1)]
    pub a: Box<[i32]>,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut m: AnyPtr = libcc2rs::c_calloc(64_usize, 1_usize);
    let mut a: Ptr<A> = m.reinterpret_cast::<A>();
    let mut b: Ptr<B> = m.reinterpret_cast::<B>();
    let mut d: Ptr<D_C_> = m.reinterpret_cast::<D_C_>();
    let mut e: Ptr<D_int_> = m.reinterpret_cast::<D_int_>();
    array_elem!(a, a, 1).write(3);
    let mut k: i32 = 1;
    printf!(b"%d\n", array_elem!(a, a, 1).read());
    printf!(b"%d\n", field!(array_elem!(b, a, 1), v).read());
    printf!(b"%d\n", {
        C::get(LvalueRef::bind(array_field_ptr!(b, a).offset((1) as isize)))
    });
    printf!(b"%d\n", field!(array_elem!(d, a, 1), v).read());
    printf!(b"%d\n", {
        C::get(LvalueRef::bind(array_field_ptr!(d, a).offset((1) as isize)))
    });
    printf!(b"%d\n", array_elem!(e, a, 1).read());
    printf!(b"%d\n", array_elem!(e, a, k).read());
    printf!(b"%d\n", {
        C::get(LvalueRef::bind(array_field_ptr!(b, a).offset((k) as isize)))
    });
    let mut p: Ptr<i32> = array_field_ptr!(e, a).offset((1) as isize);
    let mut q: Ptr<C> = array_field_ptr!(d, a).offset((1) as isize);
    let r: Ptr<C> = array_field_ptr!(b, a).offset((k) as isize);
    let mut s: C = array_elem!(d, a, k).read();
    printf!(
        b"%d %d %d %d\n",
        p.read(),
        field!(q, v).read(),
        field!(r, v).read(),
        s.v
    );
    0
}
pub fn __cpp2rust_init_globals() {}
