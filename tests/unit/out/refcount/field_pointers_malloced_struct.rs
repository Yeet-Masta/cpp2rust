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
#[byte_size(12)]
pub struct S {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
    #[offset(8)]
    pub c: i32,
}
pub fn bump_0(mut s: Ptr<S>) -> i32 {
    {
        field!(s, b).with_mut(|__v| *__v = *__v + 10)
    };
    return field!(s, b).read();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut s: Ptr<S> = libcc2rs::c_calloc((1_usize), (12usize)).reinterpret_cast::<S>();
    assert!((!((s).is_null())));
    field!(s, b).write(1);
    let __rhs = ({ bump_0((s).clone()) });
    field!(s, a).write(__rhs);
    assert!((field!(s, a).read() == 11));
    assert!((field!(s, b).read() == 11));
    field!(s, a).write(1);
    field!(s, b).write(2);
    field!(s, c).write(0);
    if ({ field!(s, a).read() } < { field!(s, b).read() })
        && (field!(s, c).with_mut(|__v| __v.postfix_inc()) == 0)
    {
        field!(s, a).write(5);
    }
    assert!(((field!(s, a).read() == 5) && (field!(s, c).read() == 1)));
    if ({ field!(s, a).read() } < { field!(s, b).read() })
        && (field!(s, c).with_mut(|__v| __v.postfix_inc()) == 0)
    {
        field!(s, a).write(6);
    }
    assert!(((field!(s, a).read() == 5) && (field!(s, c).read() == 1)));
    let mut x: i32 = ({ field!(s, a).read() } + {
        ({
            field!(s, b).write(3);
            field!(s, b).read()
        })
    });
    assert!(((x == 8) && (field!(s, b).read() == 3)));
    let mut y: i32 = 0;
    field!(s, c).write(
        ({
            y = 99;
            y
        }),
    );
    assert!(((field!(s, c).read() == 99) && (y == 99)));
    let __rhs = ({ bump_0((s).clone()) });
    {
        field!(s, a).with_mut(|__v| *__v = *__v + __rhs)
    };
    assert!(
        ((field!(s, a).read() == 18) && (field!(s, b).read() == 13) && (field!(s, c).read() == 99))
    );
    libcc2rs::c_free(((s).to_any()));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
