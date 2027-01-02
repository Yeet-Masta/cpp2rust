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
pub fn foo_1(a0: ParameterObject<RandomAccessIterator<i32>>) {
    let a0 = a0.as_pointer();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut vec_, CxxVector<i32>, |vec_| CxxVector::construct(
        vec_,
        (4_usize,)
    ));
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((vec_).begin()));
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_0,
                Constructor::construct(
                    __tmp_0.as_pointer(),
                    ((it.as_pointer()).bind_lvalue_const(),)
                )
            );
            foo_1(ParameterObject::bind(__tmp_0.as_pointer()))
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
