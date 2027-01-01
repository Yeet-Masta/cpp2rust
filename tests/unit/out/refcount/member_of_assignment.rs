extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct anon_0 {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub d: i16,
}
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct Slot_union {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl Slot_union {
    pub fn val(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn s(this: Ptr<Self>) -> Ptr<anon_0> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct SlotRef_union {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl SlotRef_union {
    pub fn p(this: Ptr<Self>) -> Ptr<Ptr<Slot_union>> {
        this.reinterpret_cast()
    }
    pub fn offset(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(72)]
pub struct state {
    #[offset(0)]
    #[byte_size(8)]
    pub top: SlotRef_union,
    #[offset(8)]
    #[byte_size(64)]
    #[array_len(8)]
    pub stack: Box<[Slot_union]>,
}
pub fn put_1(mut L: Ptr<state>, mut v: i32) {
    elem!(
        (Slot_union::val((SlotRef_union::p(field_ptr!(L, top)).read()))),
        0
    )
    .write(v);
    SlotRef_union::p(field_ptr!(L, top)).with_mut(|__v| __v.postfix_inc());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let st: Value<state> = <Value<state>>::default();
    let mut L: Ptr<state> = (st.as_pointer());
    SlotRef_union::p(field_ptr!(L, top)).write(array_field_ptr!(L, stack));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 5) {
            'for_body: {
                ({ put_1((L).clone(), (i * i)) });
            }
            i.prefix_inc();
        }
    }
    let mut a: Ptr<i32> = (Slot_union::val(
        (SlotRef_union::p(field_ptr!(L, top)).with_mut(|__v| __v.prefix_dec().clone())),
    ))
    .clone();
    printf!(b"%d\n", (a.read()));
    let mut b: Ptr<i32> =
        (Slot_union::val((SlotRef_union::p(field_ptr!(L, top)).with_mut(|__v| __v.postfix_dec()))))
            .clone();
    printf!(b"%d\n", (b.read()));
    let mut c: Ptr<i32> = (Slot_union::val(
        ({
            {
                let _ptr = SlotRef_union::p(field_ptr!(L, top));
                _ptr.write(_ptr.read() - 1)
            };
            (SlotRef_union::p(field_ptr!(L, top)).read())
        }),
    ))
    .clone();
    printf!(b"%d\n", (c.read()));
    printf!(
        b"%d\n",
        (Slot_union::val(
            (SlotRef_union::p(field_ptr!(L, top)).with_mut(|__v| __v.prefix_dec().clone()))
        )
        .read())
    );
    let mut s: u32 = 5_u32;
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new((0..4).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                (*buf.borrow_mut())[(i) as usize] =
                    b"abcdef"[(((s).wrapping_add((i as u32))).wrapping_rem(6_u32)) as usize] as i8;
            }
            i.prefix_inc();
        }
    }
    (*buf.borrow_mut())[(3) as usize] = 0_i8;
    let mut d: i8 = b"xyz"[(2) as usize] as i8;
    let mut t: Ptr<i8> = (Ptr::<i8>::from_string_literal(b"hello").offset(2));
    printf!(
        b"%s %c %s %c\n",
        buf.decay(),
        (d as i32),
        (t).clone(),
        ((Ptr::<i8>::from_string_literal(b"q").read()) as i32)
    );
    0
}
pub fn __cpp2rust_init_globals() {}
