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
    object!(mut v, CxxVector<u64>, |v| CxxVector::construct(
        v,
        (3_usize, 5_u64)
    ));
    let mut n: usize = 2_usize;
    object!(w, CxxVector<u64>, |w| CxxVector::construct(
        w.clone(),
        (n, n as u64)
    ));
    object!(mut x, CxxVector<u64>, |x| CxxVector::construct(x, (n,)));
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert_fill(
            (w.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_0,
                Constructor::construct(
                    __tmp_0.as_pointer(),
                    (
                        (({ Rc::new(RefCell::new((*w.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            n,
            n as u64,
        )
    };
    CxxVector::assign_fill(
        (w.as_pointer()).bind_lvalue(),
        n,
        (n).wrapping_add(1_usize) as u64,
    );
    object!(mut y, CxxVector<i32>, |y| CxxVector::construct(
        y,
        (3_usize, 5)
    ));
    printf!(
        b"%zu %zu %zu %zu\n",
        (v).size(),
        { (*w.borrow()).size() },
        ({ (*w.borrow()).element(0_usize) }).read(),
        ((x).size()).wrapping_add((y).size())
    );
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
}
