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
pub fn count_1(mut first: Ptr<i8>, mut last: Ptr<i8>) -> i32 {
    let mut n: i32 = 0;
    'loop_: while { (first).clone() } != { (last).clone() } {
        first.prefix_inc();
        n.prefix_inc();
    }
    return n;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"ffasdf88\0")));
    let mut e: Ptr<i8> = ((s.as_pointer()).offset((1) as isize))
        .decay()
        .offset(-((1) as isize));
    printf!(b"%d\n", (((e).clone() - s.decay()) as i64) as i32);
    printf!(b"%d\n", {
        count_1(
            s.decay(),
            ((s.as_pointer()).offset((1) as isize))
                .decay()
                .offset(-((1) as isize)),
        )
    });
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    printf!(
        b"%d\n",
        ((((a.as_pointer()).offset((1) as isize)).decay() - a.decay()) as i64) as i32
    );
    let mut last: Ptr<i32> = ((a.as_pointer()).offset((1) as isize)).decay();
    printf!(b"%d\n", elem!(last, -1_i32).read());
    object!(t, Vec<i8>, |t| {
        temporary!(__tmp_0: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_0 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            basic_string_construct_2(
                t.clone(),
                s.decay(),
                ((s.as_pointer()).offset((1) as isize))
                    .decay()
                    .offset(-((1) as isize)),
                LvalueRef::bind(__tmp_0.as_pointer()),
            )
        }
    });
    {
        let mut __bytes = (t.decay()).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    let m: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([1, 2, 3]),
        Box::<[_]>::from([4, 5, 6]),
    ])));
    let mut row: Ptr<Box<[i32]>> = (m.decay().offset(0)).offset((1) as isize);
    printf!(
        b"%d %d\n",
        (row.read())[(1) as usize],
        (((m.decay().offset(0)).offset((1) as isize))
            .decay()
            .offset((2) as isize))
        .read()
    );
    0
}
pub fn basic_string_construct_2(
    __return: Ptr<Vec<i8>>,
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let _a2 = _a2.const_cast();
    let string: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_string = DestroyGuard::new(&string);
    'loop_: while { (first).clone() } != { (last).clone() } {
        'for_body: {
            {
                let mut __tmp_1 = { first.read() };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_1);
                    (*__b0).push(0)
                })
            };
        }
        first.prefix_inc();
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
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
