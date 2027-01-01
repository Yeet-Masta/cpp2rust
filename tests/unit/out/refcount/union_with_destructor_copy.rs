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
#[byte_size(4)]
pub struct T {
    #[offset(0)]
    pub v: i32,
}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
}
impl Destructible for T {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~T %d\n", field!(this, v).read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct U {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(4)]
    pub t: T,
}
impl U {
    pub fn i(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn t(this: Ptr<Self>) -> Ptr<T> {
        field_ptr!(this, t)
    }
}
impl U {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write({
            let __u: Value<U> = Rc::new(RefCell::new(<U as ZeroInitialization>::zero_init()));
            U::i(__u.as_pointer()).write(0);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
impl Destructible for U {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct anon_1 {
    #[offset(0)]
    pub lo: i16,
    #[offset(2)]
    pub hi: i16,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_0 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_0 {
    pub fn a(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn anon_1(this: Ptr<Self>) -> Ptr<anon_1> {
        this.reinterpret_cast()
    }
    pub fn f(this: Ptr<Self>) -> Ptr<f32> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct N {
    #[offset(0)]
    #[byte_size(4)]
    pub anon_0: anon_0,
    #[offset(4)]
    pub k: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct anon_2 {
    #[offset(0)]
    pub tag: i32,
    #[offset(4)]
    pub x: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct anon_3 {
    #[offset(0)]
    pub tag: i32,
    #[offset(8)]
    pub d: f64,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(16)]
pub struct W {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    __bytes: Box<[u8]>,
}
impl W {
    pub fn a(this: Ptr<Self>) -> Ptr<anon_2> {
        this.reinterpret_cast()
    }
    pub fn b(this: Ptr<Self>) -> Ptr<anon_3> {
        this.reinterpret_cast()
    }
    pub fn tag(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(u, U::constructor_1());
    {
        let __p = ((U::t(u.as_pointer())).to_any()).reinterpret_cast::<T>();
        T::constructor_1(__p.clone(), 5);
        __p
    };
    printf!(b"%d\n", field!(U::t(u.as_pointer()), v).read());
    ({ <T as Destructible>::destroy(LvalueRef::bind((U::t(u.as_pointer())).clone())) });
    U::i(u.as_pointer()).write(7);
    printf!(b"%d\n", (U::i(u.as_pointer()).read()));
    let n: Value<N> = Rc::new(RefCell::new(<N>::default()));
    anon_0::a(field_ptr!(n.as_pointer(), anon_0)).write(131073);
    (*n.borrow_mut()).k = 1;
    printf!(
        b"%d %d\n",
        (field!(anon_0::anon_1(field_ptr!(n.as_pointer(), anon_0)), lo).read() as i32),
        (field!(anon_0::anon_1(field_ptr!(n.as_pointer(), anon_0)), hi).read() as i32)
    );
    let m: Value<N> = Rc::new(RefCell::new((*n.borrow()).clone()));
    field!(anon_0::anon_1(field_ptr!(m.as_pointer(), anon_0)), hi).write(9_i16);
    printf!(
        b"%x %x\n",
        (anon_0::a(field_ptr!(m.as_pointer(), anon_0)).read()),
        (anon_0::a(field_ptr!(n.as_pointer(), anon_0)).read())
    );
    let w: Value<W> = Rc::new(RefCell::new(<W>::default()));
    W::b(w.as_pointer()).write(anon_3 { tag: 2, d: 1.5_f64 });
    printf!(
        b"%d %g\n",
        (W::tag(w.as_pointer()).read()),
        field!(W::b(w.as_pointer()), d).read()
    );
    W::a(w.as_pointer()).write(anon_2 { tag: 1, x: 4 });
    printf!(
        b"%d %d\n",
        field!(W::b(w.as_pointer()), tag).read(),
        field!(W::a(w.as_pointer()), x).read()
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
