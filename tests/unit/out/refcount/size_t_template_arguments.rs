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
#[byte_size(24)]
pub struct A_3__4_ {
    #[offset(0)]
    pub c: usize,
    #[offset(8)]
    pub l: i64,
    #[offset(16)]
    pub d: usize,
}
impl A_3__4_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, c).write((3_u64 as usize));
        field!(this, l).write(4_i64);
        field!(this, d).write((3_u64 as usize));
        let mut p: Ptr<usize> = Ptr::alloc((3_u64 as usize));
        field!(this, d).write({ (field!(this, d).read()).wrapping_add((p.read())) });
        p.delete();
    }
    pub fn f(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (3_u64 as usize);
    }
}
pub fn g_0(x: LvalueRef<Const<usize>>) -> usize {
    let x = x.const_cast();
    return (((x.read()) as u64).wrapping_add((5_u64 as u64)) as usize);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, A_3__4_::constructor_1());
    {
        temporary!(__tmp_0: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%zu %ld %zu %zu %zu\n",
            { (*a.borrow()).c },
            { (*a.borrow()).l },
            { (*a.borrow()).d },
            ({ A_3__4_::f(LvalueRef::bind(a.as_pointer()),) }),
            ({
                temporary!(__tmp_0 = Rc::new(RefCell::new((5_u64 as usize))));
                g_0(LvalueRef::bind(__tmp_0.as_pointer()))
            })
        )
    };
    0
}
pub fn __cpp2rust_init_globals() {}
