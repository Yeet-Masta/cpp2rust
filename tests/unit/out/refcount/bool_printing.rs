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
pub fn foo_1() -> bool {
    return true;
}
pub fn bar_2() -> bool {
    return true;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut i1: i32 = 0;
    let mut i2: i32 = 1;
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(true));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(false));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(i1 != i2));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(i1 == i2));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        {
            let mut __tmp_0 = { { foo_1() } };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_0));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        {
            let mut __tmp_1 = { { bar_2() } };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_1));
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
