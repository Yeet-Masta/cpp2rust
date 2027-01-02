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
    object!(x, CxxVector<bool>, |x| CxxVector::construct(
        x.clone(),
        (3_usize,)
    ));
    {
        temporary!(__tmp_1: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_1 = Rc::new(RefCell::new({ (*x.borrow()).front() }))
        ),)
        {
            (__tmp_0,) => {
                (*__tmp_0.upgrade().deref()).write(true);
                { (*__tmp_0.upgrade().deref()).clone() }
            }
        }
    };
    {
        temporary!(__tmp_3: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_3 = Rc::new(RefCell::new({ (*x.borrow()).back() }))
        ),)
        {
            (__tmp_2,) => {
                (*__tmp_2.upgrade().deref()).write(true);
                { (*__tmp_2.upgrade().deref()).clone() }
            }
        }
    };
    let mut r: Ptr<bool> = { (*x.borrow()).back() };
    let mut q: Ptr<bool> = { (*x.borrow()).front() };
    {
        (q).write(false);
        (q).clone()
    };
    let c: Ptr<CxxVector<bool>> = x.as_pointer();
    printf!(
        b"%d%d%d %d %d %d\n",
        (({ (*x.borrow()).element(0_usize) }).read()) as i32,
        (({ (*x.borrow()).element(1_usize) }).read()) as i32,
        (({ (*x.borrow()).element(2_usize) }).read()) as i32,
        if (*c.upgrade().deref()).front().read() {
            1
        } else {
            0
        },
        if (*c.upgrade().deref()).back().read() {
            1
        } else {
            0
        },
        if (r).read() { 1 } else { 0 }
    );
    if ({ (*x.borrow()).back() }).read() {
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"yes")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
    let mut b: bool = ({ (*x.borrow()).front() }).read();
    printf!(
        b"%d\n",
        ((b) || (!(({ (*x.borrow()).back() }).read()))) as i32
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
