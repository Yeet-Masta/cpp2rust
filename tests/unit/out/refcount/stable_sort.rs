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
    let arr1: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([5, 2, 8, 1, 3])));
    stable_sort(
        ((Rc::new(RefCell::new(arr1.decay()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(arr1.decay().offset((5) as isize)))).as_pointer())
            .bind_parameter_object(),
        ((Rc::new(RefCell::new(FnPtr::<fn(i32, i32) -> bool>::new(
            |mut x: i32, mut y: i32| -> bool {
                {
                    return x < y;
                }
            },
        ))))
        .as_pointer())
        .bind_parameter_object(),
    );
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
