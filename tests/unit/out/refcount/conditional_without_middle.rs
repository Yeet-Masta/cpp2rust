extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
libcc2rs::shared_static!(
    pub static calls_0: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn next_1(mut n: i32) -> i32 {
    (*calls_0.with(Value::clone).borrow_mut()).prefix_inc();
    return n;
}
pub fn name_2(mut known: bool) -> Ptr<i8> {
    (*calls_0.with(Value::clone).borrow_mut()).prefix_inc();
    return if known {
        Ptr::<i8>::from_string_literal(b"name")
    } else {
        Ptr::<i8>::null()
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<i32> = Rc::new(RefCell::new(0));
    let b: Value<i32> = Rc::new(RefCell::new(3));
    printf!(
        b"%d %d\n",
        if ((*a.borrow()) != 0) {
            (*a.borrow())
        } else {
            (*b.borrow())
        },
        if ((*b.borrow()) != 0) {
            (*b.borrow())
        } else {
            (*a.borrow())
        }
    );
    printf!(
        b"%d %d %d\n",
        {
            let __tmp_0 = ({ next_1(4) });
            if (__tmp_0 != 0) { __tmp_0 } else { 9 }
        },
        {
            let __tmp_1 = ({ next_1(0) });
            if (__tmp_1 != 0) { __tmp_1 } else { 9 }
        },
        calls_0.with(|rc| *rc.borrow())
    );
    printf!(
        b"%s %s %d\n",
        {
            let __tmp_2 = ({ name_2(true) });
            if !(__tmp_2.clone()).is_null() {
                __tmp_2.clone()
            } else {
                Ptr::<i8>::from_string_literal(b"none")
            }
        },
        {
            let __tmp_3 = ({ name_2(false) });
            if !(__tmp_3.clone()).is_null() {
                __tmp_3.clone()
            } else {
                Ptr::<i8>::from_string_literal(b"none")
            }
        },
        calls_0.with(|rc| *rc.borrow())
    );
    if ((*a.borrow()) != 0) {
        (a.as_pointer())
    } else {
        (b.as_pointer())
    }
    .write(7);
    printf!(b"%d %d\n", (*a.borrow()), (*b.borrow()));
    let mut d: f64 = {
        let __tmp_4 = (*a.borrow_mut()).postfix_inc();
        if (__tmp_4 != 0) {
            (__tmp_4 as f64)
        } else {
            2.5_f64
        }
    };
    printf!(b"%g %d %g\n", d, { (*a.borrow()) }, {
        let __tmp_5 = ({ next_1(2) });
        if (__tmp_5 != 0) {
            (__tmp_5 as f64)
        } else {
            0.5_f64
        }
    });
    let mut nested: i32 = {
        let __tmp_6 = ({ next_1(0) });
        if (__tmp_6 != 0) {
            __tmp_6
        } else {
            {
                let __tmp_7 = ({ next_1(0) });
                if (__tmp_7 != 0) {
                    __tmp_7
                } else {
                    ({ next_1(6) })
                }
            }
        }
    };
    printf!(b"%d %d\n", nested, calls_0.with(|rc| *rc.borrow()));
    let mut p: Ptr<i32> = Ptr::<i32>::null();
    let mut q: Ptr<i32> = if !(p).is_null() {
        (p).clone()
    } else {
        (b.as_pointer())
    };
    q.write(8);
    printf!(b"%d\n", (*b.borrow()));
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = calls_0.with(|_| ());
}
