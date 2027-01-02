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
thread_local!(
    pub static disable_sized_range_1: Value<bool> = Rc::new(RefCell::new(false));
);
pub fn where_2(mut n: i32) -> i32 {
    {
        return -n;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn nested_3(mut n: i32) -> i32 {
    return ({ where_2(n) }) + 1;
}
pub fn always_4(mut n: i32) -> i32 {
    {}
    return 0;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut k: i32 = 3 as i32;
    let mut k2: i32 = 4 as i32;
    let mut r: i32 = 3;
    {
        match (
            match (
                match (
                    {
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(k));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(k2));
                            libcc2rs::cout()
                        }
                    },
                    { { where_2(r) } },
                ) {
                    (__tmp_2, mut __tmp_3) => {
                        __tmp_2.with_mut(|__v: &mut Stream| __v.put(__tmp_3));
                        (__tmp_2).clone()
                    }
                },
                { { nested_3(r) } },
            ) {
                (__tmp_1, mut __tmp_4) => {
                    __tmp_1.with_mut(|__v: &mut Stream| __v.put(__tmp_4));
                    (__tmp_1).clone()
                }
            },
        ) {
            (__tmp_0,) => {
                __tmp_0.with_mut(|__v: &mut Stream| __v.put(20 as i32));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    0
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
    let _ = disable_sized_range_1.with(|_| ());
}
