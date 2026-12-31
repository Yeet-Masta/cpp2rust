extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct s {
    #[offset(0)]
    #[byte_size(12)]
    #[array_len(3)]
    pub v: Box<[i32]>,
    #[offset(12)]
    pub w: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4])));
    let m: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([1, 2, 3]),
        Box::<[_]>::from([4, 5, 6]),
    ])));
    let mut e: Ptr<i32> = (a.decay().offset(4));
    let mut ce: Ptr<i32> = (a.decay().offset(4));
    let mut v: AnyPtr = (a.decay().offset(4)).to_any();
    let mut w: AnyPtr = (a.decay().offset(4)).to_any();
    let mut c: Ptr<i8> = (a.decay().offset(4)).reinterpret_cast::<i8>();
    let s: Value<s> = Rc::new(RefCell::new(s {
        v: Box::<[_]>::from([1, 2, 3]),
        w: 4,
    }));
    let t: Value<Box<[s]>> = Rc::new(RefCell::new(
        (0..2).map(|_| <s>::default()).collect::<Box<[s]>>(),
    ));
    let mut se: Ptr<i32> = (array_field_ptr!(s.as_pointer(), v).offset((3) as isize));
    let mut sv: AnyPtr = (array_field_ptr!(s.as_pointer(), v).offset((3) as isize)).to_any();
    let mut te: Ptr<s> = (t.decay().offset(2));
    let mut tv: AnyPtr = (t.decay().offset(2)).to_any();
    let mut me: Ptr<i32> = (m.decay().offset(0).decay().offset(3));
    let mut mv: AnyPtr = (m.decay().offset(1).decay().offset(3)).to_any();
    let mut row: Ptr<Box<[i32]>> = (m.decay().offset(2));
    printf!(
        b"%td %td %td %td\n",
        ((e).clone() - a.decay()) as i64,
        ((ce).clone() - a.decay()) as i64,
        (v.reinterpret_cast::<i32>() - a.decay()) as i64,
        (w.reinterpret_cast::<i32>() - a.decay()) as i64
    );
    printf!(
        b"%td %td %td\n",
        ((c).clone() - a.decay().reinterpret_cast::<i8>()) as i64,
        ((se).clone() - array_field_ptr!(s.as_pointer(), v)) as i64,
        (sv.reinterpret_cast::<i32>() - array_field_ptr!(s.as_pointer(), v)) as i64
    );
    printf!(
        b"%td %td %td %td %td\n",
        ((te).clone() - t.decay()) as i64,
        (tv.reinterpret_cast::<s>() - t.decay()) as i64,
        ((me).clone() - m.decay().offset(0).decay()) as i64,
        (mv.reinterpret_cast::<i32>() - m.decay().offset(1).decay()) as i64,
        ((row).clone() - m.decay()) as i64
    );
    let mut sum: i32 = 0;
    {
        let mut p: Ptr<i32> = a.decay();
        'loop_: while ({ (p).clone() } != { (a.decay().offset(4)) }) {
            'for_body: {
                sum += (p.read());
            }
            p.prefix_inc();
        }
    }
    {
        let mut p: Ptr<i32> = a.decay();
        'loop_: while ({ (p).to_any() } < { (a.decay().offset(4)).to_any() }) {
            'for_body: {
                sum += (p.read());
            }
            p.prefix_inc();
        }
    }
    printf!(b"%d\n", sum);
    return 0;
}
pub fn __cpp2rust_init_globals() {}
