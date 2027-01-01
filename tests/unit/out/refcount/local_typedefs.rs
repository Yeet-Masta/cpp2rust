extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(48)]
pub struct big_struct {
    #[offset(0)]
    pub d: f64,
    #[offset(8)]
    #[byte_size(36)]
    #[array_len(9)]
    pub a: Box<[i32]>,
}
pub fn f_0() -> usize {
    return (8usize as usize).wrapping_sub((::std::mem::size_of::<i32>() as usize));
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct t_a_struct {
    #[offset(0)]
    pub c: i8,
    #[offset(4)]
    pub t: i32,
}
pub fn g_1() -> usize {
    return (56usize as usize).wrapping_sub((48usize as usize));
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(56)]
pub struct t_a_struct_2 {
    #[offset(0)]
    pub c: i8,
    #[offset(8)]
    #[byte_size(48)]
    pub t: big_struct,
}
pub fn h_2() -> i32 {
    let mut v: local_3 = local_3 { x: 3 };
    let mut k: kind_4 = kind_4_A;
    return (((v.x as u32).wrapping_add((k as u32))) as i32);
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct local_3 {
    #[offset(0)]
    pub x: i32,
}
pub type kind_4 = u32;
pub const kind_4_A: kind_4 = 4;
pub fn i_5() -> i32 {
    let mut v: local_6 = local_6 {
        y: Box::<[_]>::from([1_i8, 2_i8, 3_i8]),
        z: 9_i16,
    };
    let mut k: kind_7 = kind_7_A;
    let w: Value<u_8> = Rc::new(RefCell::new({
        let __u: Value<u_8> = Rc::new(RefCell::new(<u_8 as ZeroInitialization>::zero_init()));
        u_8::a(__u.as_pointer()).write(5);
        Rc::try_unwrap(__u).ok().unwrap().into_inner()
    }));
    return ((((((v.z as i32) + (v.y[(2) as usize] as i32)) as u32).wrapping_add((k as u32)))
        .wrapping_add(((u_8::a(w.as_pointer()).read()) as u32))) as i32);
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(6)]
pub struct local_6 {
    #[offset(0)]
    #[byte_size(3)]
    #[array_len(3)]
    pub y: Box<[i8]>,
    #[offset(4)]
    pub z: i16,
}
pub type kind_7 = u32;
pub const kind_7_A: kind_7 = 8;
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct u_8 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl u_8 {
    pub fn a(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn b(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
}
pub fn j_9() -> i32 {
    let w: Value<u_10> = Rc::new(RefCell::new({
        let __u: Value<u_10> = Rc::new(RefCell::new(<u_10 as ZeroInitialization>::zero_init()));
        u_10::a(__u.as_pointer()).write(7_i64);
        Rc::try_unwrap(__u).ok().unwrap().into_inner()
    }));
    {
        let mut v: local_11 = local_11 { q: 1 };
        {
            u_10::a(w.as_pointer()).with_mut(|__v| *__v = *__v + (v.q as i64))
        };
    }
    return ((elem!(u_10::b(w.as_pointer()), 0).read()) as i32);
}
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct u_10 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl u_10 {
    pub fn a(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn b(this: Ptr<Self>) -> Ptr<i16> {
        this.reinterpret_cast()
    }
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct local_11 {
    #[offset(0)]
    pub q: i32,
}
pub fn k_12() -> i32 {
    let mut n: num_enum = num_enum_TWO;
    return (n as i32);
}
pub type num_enum = u32;
pub const num_enum_ONE: num_enum = 1;
pub const num_enum_TWO: num_enum = 2;
pub fn l_13() -> i32 {
    let mut n: num_enum_2 = num_enum_2_TWO;
    return (n as i32);
}
pub type num_enum_2 = u32;
pub const num_enum_2_ONE: num_enum_2 = 10;
pub const num_enum_2_TWO: num_enum_2 = 11;
pub fn m_14() -> i32 {
    let b: Value<box_union> = Rc::new(RefCell::new({
        let __u: Value<box_union> =
            Rc::new(RefCell::new(<box_union as ZeroInitialization>::zero_init()));
        box_union::a(__u.as_pointer()).write(2_i16);
        Rc::try_unwrap(__u).ok().unwrap().into_inner()
    }));
    return (((box_union::a(b.as_pointer()).read()) as i32) + (2usize as i32));
}
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(2)]
pub struct box_union {
    #[offset(0)]
    #[byte_size(2)]
    #[array_len(2)]
    __bytes: Box<[u8]>,
}
impl box_union {
    pub fn a(this: Ptr<Self>) -> Ptr<i16> {
        this.reinterpret_cast()
    }
}
pub fn o_15() -> i32 {
    let b: Value<box_union_2> = Rc::new(RefCell::new({
        let __u: Value<box_union_2> = Rc::new(RefCell::new(
            <box_union_2 as ZeroInitialization>::zero_init(),
        ));
        box_union_2::b(__u.as_pointer()).write(3);
        Rc::try_unwrap(__u).ok().unwrap().into_inner()
    }));
    return ((box_union_2::b(b.as_pointer()).read()) + (8usize as i32));
}
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct box_union_2 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl box_union_2 {
    pub fn b(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn c(this: Ptr<Self>) -> Ptr<f64> {
        this.reinterpret_cast()
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%d %d %d %d\n",
        ({ k_12() }),
        ({ l_13() }),
        ({ m_14() }),
        ({ o_15() })
    );
    printf!(
        b"%zu %zu %d %d %d\n",
        ({ f_0() }),
        ({ g_1() }),
        ({ h_2() }),
        ({ i_5() }),
        ({ j_9() })
    );
    0
}
pub fn __cpp2rust_init_globals() {}
