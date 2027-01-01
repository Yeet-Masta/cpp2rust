extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct A {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl A {
    pub fn v(this: Ptr<Self>) -> Ptr<u8> {
        this.reinterpret_cast()
    }
    pub fn a(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(12)]
pub struct B {
    #[offset(0)]
    #[byte_size(12)]
    #[array_len(12)]
    __bytes: Box<[u8]>,
}
impl B {
    pub fn m(this: Ptr<Self>) -> Ptr<[i16; 3]> {
        this.reinterpret_cast()
    }
    pub fn k(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct anon_0 {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(16)]
pub struct C {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    __bytes: Box<[u8]>,
}
impl C {
    pub fn p(this: Ptr<Self>) -> Ptr<anon_0> {
        this.reinterpret_cast()
    }
    pub fn c(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct D {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl D {
    pub fn v(this: Ptr<Self>) -> Ptr<u8> {
        this.reinterpret_cast()
    }
    pub fn a(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
thread_local!(
    pub static gd_1: Value<D> = Rc::new(RefCell::new({
        let __u: Value<D> = Rc::new(RefCell::new(<D as ZeroInitialization>::zero_init()));
        D::v(__u.as_pointer()).write_array([1_u8, 2_u8, 3_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8]);
        Rc::try_unwrap(__u).ok().unwrap().into_inner()
    }));
);
thread_local!(
    pub static gb_2: Value<B> = Rc::new(RefCell::new({
        let __u: Value<B> = Rc::new(RefCell::new(<B as ZeroInitialization>::zero_init()));
        B::m(__u.as_pointer()).write_array([[1_i16, 2_i16, 3_i16], [4_i16, 5_i16, 6_i16]]);
        Rc::try_unwrap(__u).ok().unwrap().into_inner()
    }));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<A> = Rc::new(RefCell::new({
        let __u: Value<A> = Rc::new(RefCell::new(<A as ZeroInitialization>::zero_init()));
        A::v(__u.as_pointer()).write_array([1_u8, 2_u8, 3_u8, 0_u8, 0_u8, 9_u8, 0_u8, 0_u8]);
        Rc::try_unwrap(__u).ok().unwrap().into_inner()
    }));
    let b: Value<B> = Rc::new(RefCell::new({
        let __u: Value<B> = Rc::new(RefCell::new(<B as ZeroInitialization>::zero_init()));
        B::m(__u.as_pointer()).write_array([[1_i16, 2_i16, 3_i16], [4_i16, 5_i16, 6_i16]]);
        Rc::try_unwrap(__u).ok().unwrap().into_inner()
    }));
    let c: Value<C> = Rc::new(RefCell::new({
        let __u: Value<C> = Rc::new(RefCell::new(<C as ZeroInitialization>::zero_init()));
        C::p(__u.as_pointer()).write_array([anon_0 { x: 1, y: 2 }, anon_0 { x: 3, y: 4 }]);
        Rc::try_unwrap(__u).ok().unwrap().into_inner()
    }));
    let s: Value<anon_3> = Rc::new(RefCell::new({
        let __u: Value<anon_3> = Rc::new(RefCell::new(<anon_3 as ZeroInitialization>::zero_init()));
        anon_3::s(__u.as_pointer()).write_array(b"hello\0".map(i8::from_byte));
        Rc::try_unwrap(__u).ok().unwrap().into_inner()
    }));
    printf!(
        b"%lx %d %d %s\n",
        A::a(a.as_pointer()).read(),
        (elem!(B::m(b.as_pointer()).offset((1) as isize).decay(), 2).read()) as i32,
        field!(elem!(C::p(c.as_pointer()), 1), y).read(),
        anon_3::s(s.as_pointer())
    );
    printf!(
        b"%lx %d\n",
        D::a(gd_1.with(|v| v.as_pointer())).read(),
        (elem!(
            B::m(gb_2.with(|v| v.as_pointer()))
                .offset((1) as isize)
                .decay(),
            1
        )
        .read()) as i32
    );
    (*a.borrow_mut()) = {
        let __u: Value<A> = Rc::new(RefCell::new(<A as ZeroInitialization>::zero_init()));
        A::v(__u.as_pointer()).write_array([7_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8]);
        Rc::try_unwrap(__u).ok().unwrap().into_inner()
    };
    printf!(b"%lx\n", A::a(a.as_pointer()).read());
    return 0;
}
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_3 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_3 {
    pub fn s(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn i(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = gd_1.with(|_| ());
    let _ = gb_2.with(|_| ());
}
