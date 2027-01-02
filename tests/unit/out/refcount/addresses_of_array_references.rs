extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn adr_0(x: Ptr<i32>) -> Ptr<Box<[i32]>> {
    return x.to_array(3);
}
pub fn adr2_1(x: Ptr<i32>) -> Ptr<Box<[i32]>> {
    return x.to_array(3);
}
pub fn adr3_2(x: Ptr<i32>) -> Ptr<Box<[i32]>> {
    return x.to_array(3);
}
thread_local!(
    pub static arr_3: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
);
thread_local!(
    pub static g_4: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([1, 2, 3]),
        Box::<[_]>::from([4, 5, 6]),
    ])));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut p: Ptr<Box<[i32]>> = { adr_0(arr_3.with(|v| v.decay())) };
    index!(p, 1).write(7);
    let mut q: Ptr<Box<[i32]>> = { adr2_1(arr_3.with(|v| v.decay())) };
    index!(q, 2).write(8);
    printf!(
        b"%d %d %d\n",
        {
            let __idx0 = (1) as usize;
            arr_3.with(|rc| rc.borrow()[__idx0])
        },
        {
            let __idx0 = (2) as usize;
            arr_3.with(|rc| rc.borrow()[__idx0])
        },
        ({ (p).clone() } == { (q).clone() }) as i32
    );
    let mut r: Ptr<Box<[i32]>> = { adr2_1(g_4.with(|v| v.decay()).offset(1).decay()) };
    r.prefix_dec();
    printf!(
        b"%d %zu\n",
        (r.read())[(0) as usize],
        ::std::mem::size_of::<[i32; 3]>()
    );
    let mut s: Ptr<Box<[i32]>> = { adr3_2(g_4.with(|v| v.decay()).offset(1).decay()) };
    printf!(b"%d\n", (s.read())[(2) as usize]);
    let loc: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([4, 5, 6])));
    let mut t: Ptr<Box<[i32]>> = loc.as_pointer();
    index!(t, 0).write(1);
    printf!(b"%d\n", (*loc.borrow())[(0) as usize]);
    printf!(
        b"%d\n",
        (({ adr2_1(loc.decay(),) }) == ({ adr_0(loc.decay(),) })) as i32
    );
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = arr_3.with(|_| ());
    let _ = g_4.with(|_| ());
}
