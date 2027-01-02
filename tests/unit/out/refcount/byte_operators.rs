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
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut a: u8 = 15_u8;
    let r: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([Default::default(); 3])));
    (*r.borrow_mut())[(1) as usize] = 4_u8;
    {
        match (
            {
                match (
                    {
                        match (
                            {
                                {
                                    let mut __tmp_3 = { { to_integer_1((a) | (240_u8)) } };
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_3));
                                };
                                {
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                                    libcc2rs::cout()
                                }
                            },
                            { { to_integer_1(({ (*r.borrow())[(1) as usize] }) | (a)) } },
                        ) {
                            (__tmp_2, mut __tmp_4) => {
                                __tmp_2.with_mut(|__v: &mut Stream| __v.put(__tmp_4));
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                            libcc2rs::cout()
                        }
                    },
                    { { to_integer_1((!(a)) & ({ (*r.borrow())[(1) as usize] })) } },
                ) {
                    (__tmp_1, mut __tmp_5) => {
                        __tmp_1.with_mut(|__v: &mut Stream| __v.put(__tmp_5));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    libcc2rs::cout()
                }
            },
            { { to_integer_2((!(a)) ^ ({ (*r.borrow())[(1) as usize] })) } },
        ) {
            (__tmp_0, mut __tmp_6) => {
                __tmp_0.with_mut(|__v: &mut Stream| __v.put(__tmp_6));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        ((*r.borrow_mut())[(1) as usize]) |= a;
    };
    {
        let mut __tmp_7 = { (*r.borrow())[(1) as usize] };
        ((*r.borrow_mut())[(2) as usize]) ^= __tmp_7;
    };
    {
        {
            ((*r.borrow_mut())[(2) as usize]) &= 6_u8;
        };
        {
            ((*r.borrow_mut())[(2) as usize]) |= 64_u8;
        }
    };
    object!(mut v, CxxVector<u8>, |v| CxxVector::construct(
        v,
        (3_usize, 1_u8)
    ));
    match ((v).element(0_usize), {
        ((((v).element(1_usize).read()) as u32) << (3)) as u8
    }) {
        (__tmp_8, mut __tmp_9) => __tmp_8.with_mut(|__b0| {
            (*__b0) |= __tmp_9;
        }),
    };
    let x: Ptr<u8> = match ((v).element(2_usize),) {
        (__tmp_10,) => __tmp_10.with_mut(|__b0| {
            (*__b0) ^= a;
            (__tmp_10).clone()
        }),
    };
    let __rhs = !(x.read());
    x.write(__rhs);
    {
        let __begin1: Value<RandomAccessIterator<u8>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<u8>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut b: u8 = (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .read();
            {
                {
                    let mut __tmp_11 = { { to_integer_1(b) } };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_11));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
        }
    }
    {
        match (
            {
                {
                    let mut __tmp_13 = { { to_integer_1({ (*r.borrow())[(1) as usize] }) } };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_13));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    libcc2rs::cout()
                }
            },
            { { to_integer_1({ (*r.borrow())[(2) as usize] }) } },
        ) {
            (__tmp_12, mut __tmp_14) => {
                __tmp_12.with_mut(|__v: &mut Stream| __v.put(__tmp_14));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    0
}
pub fn to_integer_1(mut b: u8) -> i32 {
    return b as i32;
}
pub fn to_integer_2(mut b: u8) -> u32 {
    return b as u32;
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
