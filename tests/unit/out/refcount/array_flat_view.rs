extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(88)]
pub struct grid {
    #[offset(0)]
    pub id: i32,
    #[offset(4)]
    #[byte_size(48)]
    #[array_len(3, 4)]
    pub m: Box<[Box<[i32]>]>,
    #[offset(52)]
    #[byte_size(32)]
    #[array_len(2, 2)]
    pub q: Box<[Box<[p]>]>,
    #[offset(84)]
    pub after: i32,
}
pub fn sum_0(mut p: Ptr<i32>, mut n: i32) -> i32 {
    let mut s: i32 = 0;
    'loop_: while (n.postfix_dec() != 0) {
        s += (p.postfix_inc().read());
    }
    return s;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([1, 2, 3]),
        Box::<[_]>::from([4, 5, 6]),
    ])));
    let mut flat: Ptr<i32> = x.decay().elements();
    let mut end: Ptr<i32> = flat.offset((6) as isize);
    {
        let mut i: Ptr<i32> = (flat).clone();
        'loop_: while ({ (i).clone() } < { (end).clone() }) {
            'for_body: {
                {
                    i.with_mut(|__v| *__v = *__v * 2)
                };
            }
            i.prefix_inc();
        }
    }
    printf!(
        b"%d %d %td\n",
        ({ sum_0((flat).clone(), 6,) }),
        (elem!(flat, 4).read()),
        ((end).clone() - (flat).clone()) as i64
    );
    let mut back: Ptr<i32> = (x.decay().offset((1) as isize)).elements();
    printf!(
        b"%d %d\n",
        (elem!(back, -1_i32).read()),
        ((back.offset(-((2) as isize))).read())
    );
    let c: Value<Box<[Box<[Box<[i32]>]>]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| {
                (0..3)
                    .map(|_| (0..4).map(|_| 0_i32).collect::<Box<[i32]>>())
                    .collect::<Box<[Box<[i32]>]>>()
            })
            .collect::<Box<[Box<[Box<[i32]>]>]>>(),
    ));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 24) {
            'for_body: {
                elem!((c.decay().decay().reinterpret_cast::<i32>()), i).write(i);
            }
            i.prefix_inc();
        }
    }
    let mut row: Ptr<Box<[i32]>> = c.decay().offset(0).decay();
    printf!(
        b"%d %d %d\n",
        (*c.borrow())[(1) as usize][(2) as usize][(3) as usize],
        (elem!(row.offset((2) as isize).decay(), 1).read()),
        ((row.offset((1) as isize)).read())[(2) as usize]
    );
    let g: Value<grid> = Rc::new(RefCell::new(grid {
        id: 1,
        m: (0..3)
            .map(|_| (0..4).map(|_| 0_i32).collect::<Box<[i32]>>())
            .collect::<Box<[Box<[i32]>]>>(),
        q: (0..2)
            .map(|_| (0..2).map(|_| <p>::default()).collect::<Box<[p]>>())
            .collect::<Box<[Box<[p]>]>>(),
        after: 0_i32,
    }));
    let mut m: Ptr<i32> = array_field_ptr!(g.as_pointer(), m).elements();
    {
        let mut i: i32 = 0;
        'loop_: while (i < 12) {
            'for_body: {
                elem!(m, i).write((i * i));
            }
            i.prefix_inc();
        }
    }
    let mut q: Ptr<p> = array_field_ptr!(g.as_pointer(), q).elements();
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                {
                    field!(elem!(q, i), x).write(i);
                    field!((q.offset((i) as isize)), y).write(-i)
                };
            }
            i.prefix_inc();
        }
    }
    let mut y: Ptr<i32> = (field_ptr!(q.offset((3) as isize), y));
    printf!(
        b"%d %d %d %d %d\n",
        (*g.borrow()).m[(2) as usize][(3) as usize],
        { (*g.borrow()).q[(1) as usize][(1) as usize].x },
        { (*g.borrow()).q[(1) as usize][(0) as usize].y },
        (y.read()),
        { (*g.borrow()).after }
    );
    let copy: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..6).map(|_| 0_i32).collect::<Box<[i32]>>()));
    {
        let mut __tmp_0 = { (copy.decay()).to_any() };
        (__tmp_0).memcpy(
            &((x.decay().decay()).to_any()),
            (::std::mem::size_of::<[i32; 6]>()),
        );
        ((__tmp_0).clone())
    };
    {
        let mut __tmp_1 = { (x.decay().elements().offset((2) as isize)).to_any() };
        (__tmp_1).memcpy(
            &((copy.decay()).to_any()),
            ((2_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize))),
        );
        ((__tmp_1).clone())
    };
    printf!(
        b"%d %d %d\n",
        (*x.borrow())[(0) as usize][(2) as usize],
        (*x.borrow())[(1) as usize][(0) as usize],
        (*copy.borrow())[(5) as usize]
    );
    let names: Value<Box<[Box<[i8]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        i8::array_from_literal(b"abc\0"),
        i8::array_from_literal(b"de\0\0"),
    ])));
    let mut s: Ptr<i8> = names.decay().elements();
    printf!(
        b"%s %c\n",
        s.offset((4) as isize),
        ((elem!(s, 5).read()) as i32)
    );
    elem!(s, 3).write((('-' as i32) as i8));
    printf!(b"%s %zu\n", (s).clone(), (s).to_c_string_iterator().count());
    0
}
pub fn __cpp2rust_init_globals() {}
