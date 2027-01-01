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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct P {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Q {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(2)]
    pub v: Box<[i32]>,
}
pub fn inc_0(mut a: i32) -> i32 {
    return (a + 1);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let ps: Value<Box<[P]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        P { x: 1, y: 2 },
        P { x: 3, y: 4 },
    ])));
    let grid: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([1, 2, 3]),
        Box::<[_]>::from([4, 5, 6]),
    ])));
    let i: Value<Ptr<i32>> = Rc::new(RefCell::new(ps.decay().reinterpret_cast::<i32>()));
    printf!(b"%d\n", (elem!((*i.borrow()), 3).read()));
    let mut g: Ptr<i32> = (grid.decay()).reinterpret_cast::<i32>();
    printf!(b"%d\n", (elem!(g, 1).read()));
    let mut h: Ptr<i32> = grid.decay().elements();
    printf!(b"%d\n", (elem!(h, 2).read()));
    let mut row: Ptr<Box<[i32]>> = (grid.decay().offset(1).decay().offset(0))
        .reinterpret_cast::<i32>()
        .to_array(3);
    printf!(b"%d\n", (row.read())[(1) as usize]);
    let mut q: Ptr<Q> = (ps.decay().offset(1)).reinterpret_cast::<Q>();
    array_elem!(q, v, 1).write(9);
    printf!(b"%d\n", { (*ps.borrow())[(1) as usize].y });
    let mut f: AnyPtr = FnPtr::<fn(i32) -> i32>::new(inc_0).to_any();
    printf!(
        b"%d\n",
        ({
            f.cast_fn::<fn(i32) -> i32>()
                .expect("ub:wrong fn type")
                .call(4)
        })
    );
    let mut n: AnyPtr = (Ptr::<i8>::null()).to_any();
    printf!(b"%d\n", (((n).is_null()) as i32));
    let mut pp: Ptr<AnyPtr> = (i.as_pointer()).reinterpret_cast::<AnyPtr>();
    printf!(
        b"%d\n",
        (({ (pp.read()) } == { (ps.decay()).to_any() }) as i32)
    );
    let mut u: usize = (*i.borrow()).to_int();
    printf!(
        b"%d\n",
        (<Ptr<i32>>::from_int((u).wrapping_add(4_usize)).read())
    );
    let mut b: Ptr<u8> = (field_ptr!(ps.decay().offset(0), y)).reinterpret_cast::<u8>();
    printf!(b"%d\n", ((elem!(b, 0).read()) as i32));
    let mut self_: AnyPtr = (f).clone();
    printf!(b"%d\n", (({ (self_).clone() } == { (f).clone() }) as i32));
    0
}
pub fn __cpp2rust_init_globals() {}
