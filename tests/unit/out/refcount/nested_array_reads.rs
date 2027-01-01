extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct anon_0 {
    #[offset(0)]
    pub x: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(112)]
pub struct s {
    #[offset(0)]
    #[byte_size(48)]
    #[array_len(3, 4)]
    pub a: Box<[Box<[i32]>]>,
    #[offset(48)]
    #[byte_size(32)]
    #[array_len(2, 2)]
    pub p: Box<[Box<[Ptr<i32>]>]>,
    #[offset(80)]
    #[byte_size(24)]
    #[array_len(2, 3)]
    pub q: Box<[Box<[anon_0]>]>,
    #[offset(104)]
    pub k: i32,
}
pub fn f_1(mut s: Ptr<s>, mut i: i32) -> i32 {
    return ({
        ({
            ({
                ({ index!(index!(field!(s, a), 1), i).read() } + {
                    (index!(index!(field!(s, p), 1), 1).cloned().read())
                })
            } + { field!(index!(index!(field!(s, q), 1), 2), x).read() })
        } + { index!(index!(field!(s, a), i), 0).with_mut(|__v| __v.postfix_inc()) })
    } + {
        ({
            {
                index!(index!(field!(s, a), 0), 1).with_mut(|__v| *__v = *__v + 2)
            };
            index!(index!(field!(s, a), 0), 1).read()
        })
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<s> = Rc::new(RefCell::new(s {
        a: Box::<[_]>::from([
            Box::<[_]>::from([1, 2, 3, 4]),
            Box::<[_]>::from([5, 6, 7, 8]),
            Box::<[_]>::from([0; 4]),
        ]),
        p: (0..2)
            .map(|_| {
                (0..2)
                    .map(|_| Ptr::<i32>::null())
                    .collect::<Box<[Ptr<i32>]>>()
            })
            .collect::<Box<[Box<[Ptr<i32>]>]>>(),
        q: (0..2)
            .map(|_| {
                (0..3)
                    .map(|_| <anon_0>::default())
                    .collect::<Box<[anon_0]>>()
            })
            .collect::<Box<[Box<[anon_0]>]>>(),
        k: 0_i32,
    }));
    (*v.borrow_mut()).k = 9;
    (*v.borrow_mut()).p[(1) as usize][(1) as usize] = (field_ptr!(v.as_pointer(), k));
    (*v.borrow_mut()).q[(1) as usize][(2) as usize].x = 3;
    printf!(b"%d\n", ({ f_1((v.as_pointer()), 2,) }));
    0
}
pub fn __cpp2rust_init_globals() {}
