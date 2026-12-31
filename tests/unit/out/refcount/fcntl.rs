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
    let mut flags: i32 = libcc2rs::c_fcntl(
        ({ (*fds.borrow())[(0) as usize] }),
        (3),
        &Box::<[VaArg]>::from([(0).into()]),
    );
    assert!((flags >= 0));
    assert!(((flags & ::libc::O_NONBLOCK) == 0));
    assert!(
        (libcc2rs::c_fcntl(
            ({ (*fds.borrow())[(0) as usize] }),
            (4),
            &Box::<[VaArg]>::from([(flags | ::libc::O_NONBLOCK).into(),])
        ) == 0)
    );
    flags = libcc2rs::c_fcntl(
        ({ (*fds.borrow())[(0) as usize] }),
        (3),
        &Box::<[VaArg]>::from([(0).into()]),
    );
    assert!(((flags & ::libc::O_NONBLOCK) != 0));
    let b: Value<i8> = Rc::new(RefCell::new(0_i8));
    assert!(
        ({
            let mut __tmp_1 = { (b.as_pointer()).to_any() };
            match FdRegistry::with_fd(({ (*fds.borrow())[(0) as usize] }), |__fd| {
                (__tmp_1)
                    .reinterpret_cast::<u8>()
                    .with_slice_mut((1_usize), |__buf| nix::unistd::read(__fd, __buf))
            }) {
                Ok(__n) => __n as isize,
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        } == (-1_i32 as isize))
    );
    assert!(
        ((libcc2rs::c_fcntl(
            ({ (*fds.borrow())[(0) as usize] }),
            (1),
            &Box::<[VaArg]>::from([(0).into(),])
        ) & 1)
            == 0)
    );
    assert!(
        (libcc2rs::c_fcntl(
            ({ (*fds.borrow())[(0) as usize] }),
            (2),
            &Box::<[VaArg]>::from([(1).into(),])
        ) == 0)
    );
    assert!(
        ((libcc2rs::c_fcntl(
            ({ (*fds.borrow())[(0) as usize] }),
            (1),
            &Box::<[VaArg]>::from([(0).into(),])
        ) & 1)
            != 0)
    );
    assert!((FdRegistry::close(({ (*fds.borrow())[(0) as usize] })) == 0));
    assert!((FdRegistry::close(({ (*fds.borrow())[(1) as usize] })) == 0));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
