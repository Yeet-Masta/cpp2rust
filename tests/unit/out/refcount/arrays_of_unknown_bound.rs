extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn sum_0(a: Ptr<i32>) -> i32 {
    return (elem!(a, 0).read()) + (elem!(a, 1).read());
}
pub fn first_1(mut p: Ptr<Box<[i32]>>) -> i32 {
    return (p.read())[(0) as usize];
}
pub fn rvalue_2(a: Ptr<i32>) -> i32 {
    return elem!(a, 1).read();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    {
        temporary!(__tmp_7: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_9: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        {
            match (
                match (
                    match (
                        match (
                            {
                                let mut __tmp_4 = { { sum_0(a.decay()) } };
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_4));
                                libcc2rs::cout()
                            },
                            { { first_1(a.as_pointer()) } },
                        ) {
                            (__tmp_3, mut __tmp_5) => {
                                __tmp_3.with_mut(|__v: &mut Stream| __v.put(__tmp_5));
                                (__tmp_3).clone()
                            }
                        },
                        {
                            {
                                temporary!(
                                    __tmp_7 = Rc::new(RefCell::new(Box::<[_]>::from([4, 5,])))
                                );
                                sum_0(__tmp_7.decay())
                            }
                        },
                    ) {
                        (__tmp_2, mut __tmp_6) => {
                            __tmp_2.with_mut(|__v: &mut Stream| __v.put(__tmp_6));
                            (__tmp_2).clone()
                        }
                    },
                    {
                        {
                            rvalue_2(
                                temporary!(
                                    __tmp_9 = Rc::new(RefCell::new(Box::<[_]>::from([6, 7,])))
                                )
                                .decay(),
                            )
                        }
                    },
                ) {
                    (__tmp_1, mut __tmp_8) => {
                        __tmp_1.with_mut(|__v: &mut Stream| __v.put(__tmp_8));
                        (__tmp_1).clone()
                    }
                },
                { { sum_0(table_3.with(|v| v.decay())) } },
            ) {
                (__tmp_0, mut __tmp_10) => {
                    __tmp_0.with_mut(|__v: &mut Stream| __v.put(__tmp_10));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    let r: Ptr<i32> = a.decay();
    elem!(r, 2).write(9);
    let s: Ptr<i32> = a.decay();
    {
        {
            {
                let mut __tmp_11 = { (*a.borrow())[(2) as usize] };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_11));
            };
            {
                let mut __tmp_12 = { elem!(s, 2).read() };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_12));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    0
}
thread_local!(
    pub static table_3: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([10, 20])));
);
pub fn __cpp2rust_init_globals() {
    let _ = table_3.with(|_| ());
}
