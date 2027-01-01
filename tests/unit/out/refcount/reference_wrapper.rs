extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
pub fn set_1(mut ref_: Ptr<i32>, mut val: i32) {
    (ref_).write(val);
}
pub fn read_2(mut ref_: Ptr<i32>) -> i32 {
    let r: Ptr<i32> = (ref_).clone();
    return r.read();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let i1: Value<i32> = Rc::new(RefCell::new(10));
    let mut ref_1: Ptr<i32> = (i1.as_pointer()).bind_lvalue().as_pointer();
    (ref_1).write(20);
    let i2: Ptr<i32> = (ref_1).clone();
    {
        i2.with_mut(|__v| *__v = *__v + 5)
    };
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put({ *i1.borrow() }));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let i3: Value<i32> = Rc::new(RefCell::new(1));
    let i4: Value<i32> = Rc::new(RefCell::new(2));
    let mut ref_3: Ptr<i32> = (i3.as_pointer()).bind_lvalue().as_pointer();
    let mut ref_4: Ptr<i32> = (i4.as_pointer()).bind_lvalue().as_pointer();
    (ref_3).write((ref_4).read());
    {
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put({ *i3.borrow() }));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put({ *i4.borrow() }));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        set_1((ref_1).clone(), 99)
    };
    {
        match (
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put({ *i1.borrow() }));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    libcc2rs::cout()
                }
            },
            { { read_2((ref_1).clone()) } },
        ) {
            (__tmp_0, mut __tmp_1) => {
                __tmp_0.with_mut(|__v: &mut Stream| __v.put(__tmp_1));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let point: Value<Point> = Rc::new(RefCell::new(Point { x: 3, y: 4 }));
    let mut point_ref: Ptr<Point> = (point.as_pointer()).bind_lvalue().as_pointer();
    field!(point_ref, x).write(30);
    field!(point_ref, y).write(40);
    {
        {
            {
                {
                    let mut __tmp_2 = { { (*point.borrow()).x } };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_2));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
            {
                let mut __tmp_3 = { { (*point.borrow()).y } };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_3));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    return 0;
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
