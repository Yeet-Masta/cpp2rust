extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let fds: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..2).map(|_| 0_i32).collect::<Box<[i32]>>()));
    assert!(
        ({
            let mut __tmp_0 = { fds.decay() };
            match nix::unistd::pipe() {
                Ok((__r, __w)) => {
                    (__tmp_0).write(FdRegistry::register(__r));
                    elem!((__tmp_0), 1).write(FdRegistry::register(__w));
                    0
                }
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        } == 0)
    );
    assert!(
        (libcc2rs::c_write(
            ({ (*fds.borrow())[(1) as usize] }),
            ((Ptr::<i8>::from_string_literal(b"x")).to_any()),
            (1_usize)
        ) == 1_isize)
    );
    let pfd: Value<Box<[libcc2rs::Pollfd]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| Default::default())
            .collect::<Box<[libcc2rs::Pollfd]>>(),
    ));
    (*pfd.borrow_mut())[(0) as usize].fd = (*fds.borrow())[(0) as usize];
    (*pfd.borrow_mut())[(0) as usize].events = 1_i16;
    (*pfd.borrow_mut())[(0) as usize].revents = 0_i16;
    (*pfd.borrow_mut())[(1) as usize].fd = -1_i32;
    (*pfd.borrow_mut())[(1) as usize].events = 1_i16;
    (*pfd.borrow_mut())[(1) as usize].revents = 42_i16;
    assert!((libcc2rs::c_poll((pfd.decay()), (2 as ::libc::nfds_t), (0)) == 1));
    assert!(((({ (*pfd.borrow())[(0) as usize].revents } as i32) & 1) != 0));
    assert!((({ (*pfd.borrow())[(1) as usize].revents } as i32) == 0));
    let ch: Value<i8> = Rc::new(RefCell::new(0_i8));
    assert!(
        (libcc2rs::c_read(
            ({ (*fds.borrow())[(0) as usize] }),
            ((ch.as_pointer()).to_any()),
            (1_usize)
        ) == 1_isize)
    );
    assert!((FdRegistry::close(({ (*fds.borrow())[(0) as usize] })) == 0));
    assert!((FdRegistry::close(({ (*fds.borrow())[(1) as usize] })) == 0));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
