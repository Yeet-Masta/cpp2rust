extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn impl_0(mut x: i32) -> i32 {
    return (x * 2);
}
thread_local!(
    pub static counter_1: Value<i32> = Rc::new(RefCell::new(3));
);
pub fn resolve_2() -> FnPtr<fn(i32) -> i32> {
    return FnPtr::<fn(i32) -> i32>::new(impl_0);
}
pub fn chosen_3(mut x: i32) -> i32 {
    return ({ ({ resolve_2() }).call(x) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    (*counter_1.with(Value::clone).borrow_mut()).postfix_inc();
    printf!(
        b"%d %d %d %d\n",
        ({ impl_0(2,) }),
        ({ impl_0(3,) }),
        counter_1.with(|rc| *rc.borrow()),
        ({ chosen_3(4,) })
    );
    let mut f: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(impl_0);
    return (({ f.call(1) }) - 2);
}
pub fn __cpp2rust_init_globals() {
    let _ = counter_1.with(|_| ());
}
