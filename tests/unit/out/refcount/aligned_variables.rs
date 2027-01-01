extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static buffer_0: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..3).map(|_| 0_i8).collect::<Box<[i8]>>()));
);
thread_local!(
    pub static global_1: Value<i32> = Rc::new(RefCell::new(7));
);
pub fn sum_2(mut p: Ptr<i32>, mut n: i32) -> i32 {
    let mut s: i32 = 0;
    'loop_: while n.postfix_dec() != 0 {
        s += p.postfix_inc().read();
    }
    return s;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let values: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5])));
    let d: Value<f64> = Rc::new(RefCell::new(1.5_f64));
    (*values.borrow_mut())[(2) as usize] +=
        (*global_1.with(Value::clone).borrow_mut()).postfix_inc();
    (*calls_3.with(Value::clone).borrow_mut()).postfix_inc();
    (*buffer_0.with(Value::clone).borrow_mut())[(1) as usize] = 'x' as i8;
    (*d.borrow_mut()) *= 2_f64;
    let mut p: Ptr<f64> = d.as_pointer();
    {
        p.with_mut(|__v| *__v = *__v + 1_f64)
    };
    {
        let __begin1: Value<Ptr<i32>> = Rc::new(RefCell::new(values.decay()));
        let __end1: Value<Ptr<i32>> =
            Rc::new(RefCell::new(values.decay().offset((5_i64) as isize)));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let v: Ptr<i32> = (*__begin1.borrow()).clone();
            v.with_mut(|__v| __v.postfix_inc());
        }
    }
    printf!(
        b"%d %d %d %c %g\n",
        { sum_2(values.decay(), 5,) },
        global_1.with(|rc| *rc.borrow()),
        calls_3.with(|rc| *rc.borrow()),
        ({
            let __idx0 = (1) as usize;
            buffer_0.with(|rc| rc.borrow()[__idx0])
        }) as i32,
        *d.borrow()
    );
    printf!(
        b"%zu %zu\n",
        ::std::mem::align_of::<i32>(),
        ::std::mem::size_of::<[i32; 5]>()
    );
    return 0;
}
thread_local!(
    static calls_3: Value<i32> = Rc::new(RefCell::new(2));
);
pub fn __cpp2rust_init_globals() {
    let _ = buffer_0.with(|_| ());
    let _ = global_1.with(|_| ());
}
