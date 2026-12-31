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
    let n: Value<i32> = Rc::new(RefCell::new(-1_i32));
    if ({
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
    } != 0)
    {
        return 1;
    }
    match FdRegistry::with_fd(({ (*fds.borrow())[(1) as usize] }), |__fd| {
        ((Ptr::<i8>::from_string_literal(b"hello")).to_any())
            .reinterpret_cast::<u8>()
            .with_slice((5_usize), |__buf| nix::unistd::write(__fd, __buf))
    }) {
        Ok(__n) => __n as isize,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    printf!(
        b"%d ",
        libcc2rs::c_ioctl(
            ({ (*fds.borrow())[(0) as usize] }),
            (21531_u64),
            &Box::<[VaArg]>::from([(n.as_pointer()).into(),])
        )
    );
    printf!(b"%d\n", (*n.borrow()));
    let on: Value<i32> = Rc::new(RefCell::new(1));
    printf!(
        b"%d ",
        libcc2rs::c_ioctl(
            ({ (*fds.borrow())[(0) as usize] }),
            (21537_u64),
            &Box::<[VaArg]>::from([(on.as_pointer()).into(),])
        )
    );
    printf!(
        b"%d\n",
        (((libcc2rs::c_fcntl(
            ({ (*fds.borrow())[(0) as usize] }),
            (3),
            &Box::<[VaArg]>::from([])
        ) & ::libc::O_NONBLOCK)
            != 0) as i32)
    );
    let ws: Value<libcc2rs::Winsize> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_1 = { (ws.as_pointer()).to_any() };
        (__tmp_1).memset((0) as u8, (8usize));
        ((__tmp_1).clone())
    };
    let mut r: i32 = libcc2rs::c_ioctl(
        ({ (*fds.borrow())[(0) as usize] }),
        (21523_u64),
        &Box::<[VaArg]>::from([(ws.as_pointer()).into()]),
    );
    printf!(
        b"%d %d %d\n",
        r,
        (((r < 0) && ((libcc2rs::cpp2rust_errno().read()) == libc::ENOTTY)) as i32),
        ({ (*ws.borrow()).ws_row } as i32)
    );
    libcc2rs::cpp2rust_errno().write(0);
    r = libcc2rs::c_ioctl(
        ({ (*fds.borrow())[(0) as usize] }),
        (0_u64),
        &Box::<[VaArg]>::from([(n.as_pointer()).into()]),
    );
    printf!(
        b"%d %d\n",
        r,
        (((libcc2rs::cpp2rust_errno().read()) == libc::ENOTTY) as i32)
    );
    r = libcc2rs::c_ioctl(
        ({ (*fds.borrow())[(0) as usize] }),
        (21585_u64),
        &Box::<[VaArg]>::from([]),
    );
    printf!(
        b"%d %d\n",
        r,
        (libcc2rs::c_fcntl(
            ({ (*fds.borrow())[(0) as usize] }),
            (1),
            &Box::<[VaArg]>::from([])
        ) & 1)
    );
    FdRegistry::close(({ (*fds.borrow())[(0) as usize] }));
    FdRegistry::close(({ (*fds.borrow())[(1) as usize] }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
