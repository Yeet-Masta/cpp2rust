extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    TypeTraits, CppRecord, TriviallyDefaultConstructible, Destructible, TriviallyDestructible,
)]
#[byte_size(4)]
pub struct Tail {
    #[offset(0)]
    pub n: u16,
    #[offset(2)]
    #[byte_size(1)]
    #[array_len(1)]
    pub a: Box<[u8]>,
}
impl Tail {
    pub fn get(this: LvalueRef<Const<Self>>, mut i: i32) -> i32 {
        let this = this.const_cast();
        return (array_elem!(this, a, i).read()) as i32;
    }
}
#[derive(
    TypeTraits, CppRecord, TriviallyDefaultConstructible, Destructible, TriviallyDestructible,
)]
#[byte_size(6)]
pub struct F0 {
    #[offset(0)]
    pub format: u16,
    #[offset(2)]
    #[byte_size(4)]
    pub t: Tail,
}
impl F0 {
    pub fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return ({ Tail::get(LvalueRef::bind(field_ptr!(this, t)), 0) })
            + (field!(field!(this, t), n).read() as i32);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct F2 {
    #[offset(0)]
    pub format: u16,
    #[offset(2)]
    #[byte_size(6)]
    #[array_len(3)]
    pub v: Box<[u16]>,
}
#[derive(TypeTraits, VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_0 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_0 {
    pub fn format(this: Ptr<Self>) -> Ptr<u16> {
        this.reinterpret_cast()
    }
    pub fn f0(this: Ptr<Self>) -> Ptr<F0> {
        this.reinterpret_cast()
    }
    pub fn f2(this: Ptr<Self>) -> Ptr<F2> {
        this.reinterpret_cast()
    }
}
#[derive(
    TypeTraits, CppRecord, TriviallyDefaultConstructible, Destructible, TriviallyDestructible,
)]
#[byte_size(8)]
pub struct Look {
    #[offset(0)]
    #[byte_size(8)]
    pub u: anon_0,
}
impl Look {
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        'switch: {
            match { (anon_0::format(field_ptr!(this, u)).read()) as i32 } {
                __v if __v == 0 => {
                    return { F0::sum(LvalueRef::bind((anon_0::f0(field_ptr!(this, u))).clone())) };
                }
                __v if __v == 2 => {
                    return (array_elem!(anon_0::f2(field_ptr!(this, u)), v, 1).read()) as i32;
                }
                _ => {
                    return -1_i32;
                }
            }
        };
        panic!("ub: non-void function does not return a value")
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        0_u8, 0_u8, 5_u8, 0_u8, 7_u8, 0_u8, 0_u8, 0_u8,
    ])));
    let b: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        2_u8, 0_u8, 1_u8, 0_u8, 9_u8, 0_u8, 3_u8, 0_u8,
    ])));
    printf!(
        b"%d %d\n",
        { Look::get(LvalueRef::bind(a.decay().reinterpret_cast::<Look>()),) },
        { Look::get(LvalueRef::bind(b.decay().reinterpret_cast::<Look>()),) }
    );
    0
}
pub fn __cpp2rust_init_globals() {}
