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
#[byte_size(12)]
pub struct B {
    #[offset(0)]
    pub b0: i32,
    #[offset(4)]
    #[byte_size(8)]
    #[array_len(4)]
    pub b1: Box<[i16]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct D {
    #[offset(0)]
    #[byte_size(12)]
    pub __base: B,
    #[offset(12)]
    pub d: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(52)]
pub struct E2 {
    #[offset(0)]
    pub pad: i8,
    #[offset(4)]
    #[byte_size(48)]
    #[array_len(3)]
    pub ds: Box<[D]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct U {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl U {
    pub fn u32(this: Ptr<Self>) -> Ptr<u32> {
        this.reinterpret_cast()
    }
    pub fn u16(this: Ptr<Self>) -> Ptr<u16> {
        this.reinterpret_cast()
    }
    pub fn u8(this: Ptr<Self>) -> Ptr<u8> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct anon_0 {
    #[offset(0)]
    pub q: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_1 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_1 {
    pub fn z(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn zz(this: Ptr<Self>) -> Ptr<i16> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct G {
    #[offset(0)]
    pub cp: i32,
    #[offset(4)]
    #[byte_size(4)]
    pub var1: U,
    #[offset(8)]
    #[byte_size(4)]
    pub var2: U,
    #[offset(12)]
    #[byte_size(8)]
    #[array_len(2)]
    pub in_: Box<[anon_0]>,
    #[offset(20)]
    #[byte_size(4)]
    pub anon_1: anon_1,
}
pub fn main() {
    let size: usize = ::std::env::args().map(|arg| arg.len() + 1).sum();
    let args: Value<Box<[i8]>> = Rc::new(RefCell::new(vec![0; size].into_boxed_slice()));
    let args_ptr: Ptr<i8> = args.decay();
    let mut off = 0;
    let argv: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(
        ::std::env::args()
            .map(|arg| {
                let ptr = args_ptr.offset(off);
                ptr.write_c_bytes(arg.as_bytes());
                off += arg.len() + 1;
                ptr
            })
            .chain(::std::iter::once(Ptr::null()))
            .collect(),
    ));
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0(::std::env::args().len() as i32, argv.decay()));
}
fn main_0(argc: i32, _a1: Ptr<Ptr<i8>>) -> i32 {
    printf!(b"%zu %zu\n", 10_usize, 16_usize);
    printf!(b"%zu %zu %zu\n", 4_usize, 8_usize, 12_usize);
    printf!(b"%zu %zu\n", 42_usize, 4_usize + ((argc) as usize) * 16);
    printf!(b"%zu %zu\n", 22_usize, 4_usize + ((argc + 1) as usize) * 1);
    let d: Value<D> = Rc::new(RefCell::new(<D>::default()));
    array_elem!(field_ptr!(d.as_pointer(), __base), b1, 1).write(3_i16);
    printf!(
        b"%d\n",
        (array_elem!(field_ptr!(d.as_pointer(), __base), b1, 1).read()) as i32
    );
    0
}
pub fn __cpp2rust_init_globals() {}
