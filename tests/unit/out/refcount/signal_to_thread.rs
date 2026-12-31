extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
libcc2rs::shared_static!(
    pub static handled_0: Value<i32> = Rc::new(RefCell::new(0_i32));
);
libcc2rs::shared_static!(
    pub static handled_by_1: Value<u64> = Rc::new(RefCell::new(0_u64));
);
pub fn h_2(mut s: i32) {
    {
        let __rhs = ::std::hint::black_box(s);
        let __access = ::libcc2rs::VolatileAccess::new();
        handled_0.with(|rc| *rc.borrow_mut() = __rhs)
    };
    handled_by_1.with(|rc| *rc.borrow_mut() = libcc2rs::thread_id());
}
pub fn sleeper_3(mut arg: AnyPtr) -> AnyPtr {
    arg.reinterpret_cast::<u64>().write(libcc2rs::thread_id());
    'loop_: while !(::libcc2rs::VolatileAccess::new().get({ handled_0.with(|rc| *rc.borrow()) })
        != 0)
    {
        libcc2rs::c_usleep((500_u32));
    }
    return AnyPtr::default();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let t: Value<u64> = Rc::new(RefCell::new(0_u64));
    let self_: Value<u64> = Rc::new(RefCell::new(0_u64));
    libcc2rs::set_signal_handler((10), (FnPtr::<fn(i32)>::new(h_2)));
    libcc2rs::c_pthread_create(
        (t.as_pointer()),
        (Ptr::<PthreadAttr>::null()),
        (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(sleeper_3)),
        ((self_.as_pointer()).to_any()),
    );
    libcc2rs::c_usleep((2000_u32));
    libcc2rs::c_pthread_kill(({ (*t.borrow()) }), (10));
    libcc2rs::c_pthread_join(({ (*t.borrow()) }), (Ptr::<AnyPtr>::null()));
    printf!(
        b"%d %d\n",
        ((handled_by_1.with(|rc| *rc.borrow()) == (*t.borrow())) as i32),
        (((*self_.borrow()) == (*t.borrow())) as i32)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = handled_0.with(|_| ());
    let _ = handled_by_1.with(|_| ());
}
