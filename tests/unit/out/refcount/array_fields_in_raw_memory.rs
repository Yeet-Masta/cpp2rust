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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct Key {
    #[offset(0)]
    pub cur: i32,
    #[offset(4)]
    pub next: i32,
    #[offset(8)]
    pub lock: bool,
}
impl Key {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, cur).write(0_i32);
        field!(this, next).write(0_i32);
        field!(this, lock).write(false);
        let __rhs = {
            field!(this, next).write(-1_i32);
            field!(this, next).read()
        };
        field!(this, cur).write(__rhs);
        field!(this, lock).write(false);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Buf {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<f32>,
    #[offset(8)]
    pub n: i32,
}
impl Buf {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, p).write(Ptr::<f32>::null());
        field!(this, n).write(0_i32);
        field!(this, p).write(Ptr::<f32>::null());
        field!(this, n).write(0);
    }
}
impl Destructible for Buf {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_free(((field!(this, p).cloned()).to_any()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(184)]
pub struct Ctx {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    #[byte_size(60)]
    #[array_len(5)]
    pub keys: Box<[Key]>,
    #[offset(64)]
    #[byte_size(72)]
    #[array_len(2, 3)]
    pub grid: Box<[Box<[Key]>]>,
    #[offset(136)]
    #[byte_size(32)]
    #[array_len(2)]
    pub bufs: Box<[Buf]>,
    #[offset(168)]
    #[byte_size(12)]
    #[array_len(3)]
    pub plain: Box<[i32]>,
}
impl Ctx {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32) {
        field!(this, a).write(x);
        for __tmp_0 in 0..5 {
            Key::constructor_1(field_ptr!(this, keys).decay().offset(__tmp_0));
        }
        for __tmp_1 in 0..2 {
            for __tmp_2 in 0..3 {
                Key::constructor_1(
                    field_ptr!(this, grid)
                        .decay()
                        .offset(__tmp_1)
                        .decay()
                        .offset(__tmp_2),
                );
            }
        }
        for __tmp_3 in 0..2 {
            Buf::constructor_1(field_ptr!(this, bufs).decay().offset(__tmp_3));
        }
        field!(this, plain).write((0..3).map(|_| 0_i32).collect::<Box<[i32]>>());
        array_elem!(this, plain, 0).write(1);
        let __rhs = {
            array_elem!(this, plain, 2).write(2);
            (array_elem!(this, plain, 2).read())
        };
        array_elem!(this, plain, 1).write(__rhs);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut c: Ptr<Ctx> = {
        let __p = (libcc2rs::c_malloc((184usize))).reinterpret_cast::<Ctx>();
        Ctx::constructor_1(__p.clone(), 3);
        __p
    };
    printf!(
        b"%d %d %d %d\n",
        field!(c, a).read(),
        field!(array_elem!(c, keys, 4), cur).read(),
        field!(index!(index!(field!(c, grid), 1), 2), next).read(),
        field!(array_elem!(c, bufs, 1), n).read()
    );
    field!(array_elem!(c, keys, 2), cur).write(9);
    let mut k: Ptr<Key> = (array_field_ptr!(c, keys).offset((1) as isize));
    k.prefix_inc();
    printf!(b"%d\n", field!(k, cur).read());
    let __rhs = libcc2rs::c_malloc((8_usize)).reinterpret_cast::<f32>();
    field!(array_elem!(c, bufs, 0), p).write(__rhs);
    elem!(field!(array_elem!(c, bufs, 0), p).cloned(), 1).write(2.5_f32);
    printf!(
        b"%g\n",
        ((elem!(field!(array_elem!(c, bufs, 0), p).cloned(), 1).read()) as f64)
    );
    let d: Value<Ctx> = Rc::new(RefCell::new((*c.upgrade().deref()).clone()));
    let _dtor_d = DestroyGuard::new(&d);
    field!(array_elem!(d.as_pointer(), bufs, 0), p).write(Ptr::<f32>::null());
    printf!(
        b"%d\n",
        field!(array_elem!(d.as_pointer(), keys, 2), cur).read()
    );
    Destructible::destroy(ReferenceBinding::bind_lvalue((c).clone()));
    libcc2rs::c_free(((c).to_any()));
    0
}
pub fn __cpp2rust_init_globals() {}
