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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct BN {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    pub t: Box<[u8]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct C {
    #[offset(0)]
    pub c: i8,
    #[offset(16)]
    pub i: i32,
    #[offset(20)]
    pub d: i8,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct D {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: BN,
    #[offset(8)]
    pub e: i8,
}
pub fn g_0() -> i32 {
    return 8_usize as i32;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Opt_double_ {
    #[offset(0)]
    pub has: bool,
    #[offset(8)]
    #[byte_size(8)]
    #[array_len(8)]
    pub buf: Box<[u8]>,
}
impl Opt_double_ {
    pub fn p(this: LvalueRef<Self>) -> Ptr<f64> {
        let this = this.as_pointer();
        return array_field_ptr!(this, buf).reinterpret_cast::<f64>();
    }
    pub fn constructor_1(this: Ptr<Self>, mut v: f64) {
        field!(this, has).write(true);
        field!(this, buf).write((0..8).map(|_| 0_u8).collect::<Box<[u8]>>());
        {
            let __p = ((array_field_ptr!(this, buf)).to_any()).reinterpret_cast::<f64>();
            (__p.clone()).write(v);
            __p
        };
    }
}
impl Destructible for Opt_double_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        _ = { Opt_double_::p(LvalueRef::bind(this.clone())) };
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(b"%d %zu %d\n", 8_usize as i32, 8usize, { g_0() });
    printf!(
        b"%zu %zu %zu %zu %zu\n",
        32usize,
        16usize,
        16_usize,
        20_usize,
        16usize
    );
    let mut c: C = C {
        c: 1_i8,
        i: 2,
        d: 3_i8,
    };
    let mut cs: [C; 2] = [c, c];
    cs[(1) as usize].i = 7;
    printf!(b"%d %d\n", cs[(0) as usize].i, cs[(1) as usize].i);
    object!(o, Opt_double_::constructor_1(2.5_f64));
    printf!(
        b"%g %zu %zu %d\n",
        ({ Opt_double_::p(LvalueRef::bind(o.as_pointer()),) }).read(),
        16usize,
        8usize,
        ((({ Opt_double_::p(LvalueRef::bind(o.as_pointer()),) }).to_int() as u64)
            .wrapping_rem(::std::mem::align_of::<f64>() as u64)) as i32
    );
    0
}
pub fn __cpp2rust_init_globals() {}
