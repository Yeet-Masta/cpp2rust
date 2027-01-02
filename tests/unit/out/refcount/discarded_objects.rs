extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn sum_0(mut p: Ptr<Box<[i32]>>, mut n: i32) -> i32 {
    let mut s: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while i < n {
            'for_body: {
                s += (p.read())[(i) as usize];
            }
            i.postfix_inc();
        }
    }
    return s;
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct row {
    #[offset(0)]
    #[byte_size(8)]
    pub cells: Ptr<Box<[i32]>>,
}
pub fn fill_1(mut p: Ptr<Box<[i32]>>, mut n: i32) {
    {
        let mut i: i32 = 0;
        'loop_: while i < n {
            'for_body: {
                index!(p, i).write(i * i);
            }
            i.postfix_inc();
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4])));
    let mut p: Ptr<Box<[i32]>> = (a.decay()).reinterpret_cast::<i32>().to_unbounded_array();
    printf!(
        b"%d %d\n",
        {
            sum_0(
                (a.decay()).reinterpret_cast::<i32>().to_unbounded_array(),
                4,
            )
        },
        (p.read())[(2) as usize]
    );
    {
        fill_1((p).clone(), 4)
    };
    let mut r: row = row {
        cells: (a.decay()).reinterpret_cast::<i32>().to_unbounded_array(),
    };
    let mut q: Ptr<i32> = r.cells.decay();
    printf!(
        b"%d %d %d\n",
        elem!(q, 3).read(),
        (r.cells.read())[(2) as usize],
        ({ (p).clone() } == { (a.decay()).reinterpret_cast::<i32>().to_unbounded_array() }) as i32
    );
    let mut e: Ptr<i32> = (p).decay().offset(1);
    printf!(b"%d\n", e.read());
    let mut back: Ptr<Box<[i32]>> = p.decay().reinterpret_cast::<i32>().to_array(4);
    printf!(
        b"%zu %d\n",
        ::std::mem::size_of::<[i32; 4]>(),
        (back.read())[(3) as usize]
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
