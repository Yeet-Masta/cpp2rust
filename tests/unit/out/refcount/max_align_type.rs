extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(32)]
pub struct Al {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
}
impl Al {
    pub fn a(this: Ptr<Self>) -> Ptr<[u128; 2]> {
        this.reinterpret_cast()
    }
    pub fn c(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(48)]
pub struct R {
    #[offset(0)]
    pub n: i32,
    #[offset(16)]
    #[byte_size(32)]
    pub m: [u128; 2],
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let u: Value<Al> = <Value<Al>>::default();
    elem!(Al::c(u.as_pointer()), 0).write(3_i8);
    printf!(
        b"%d %d\n",
        ((elem!(Al::c(u.as_pointer()), 0).read()) as i32),
        ((32usize >= 32_usize) as i32)
    );
    let r: Value<R> = Rc::new(RefCell::new(R { n: 4, m: [0; 2] }));
    printf!(b"%d\n", { (*r.borrow()).n });
    let mut p: Ptr<[u128; 2]> = libcc2rs::c_malloc((32usize)).reinterpret_cast::<[u128; 2]>();
    printf!(
        b"%d\n",
        ((((p.to_int()).wrapping_rem(8_usize)) == 0_usize) as i32)
    );
    libcc2rs::c_free(((p).to_any()));
    let mut a: AnyPtr = (r.as_pointer()).to_any();
    let mut b: AnyPtr = (field_ptr!(r.as_pointer(), n)).to_any();
    printf!(b"%d\n", (({ (a).clone() } == { (b).clone() }) as i32));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
