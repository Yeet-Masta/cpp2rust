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
    let mut fd: i32 = {
        let __mode = match Box::<[VaArg]>::from([(384).into()]).first() {
            Some(__m) => nix::sys::stat::Mode::from_bits_truncate(i32::get(__m) as ::libc::mode_t),
            None => nix::sys::stat::Mode::empty(),
        };
        match (Ptr::<i8>::from_string_literal(b"cpp2rust_fcntl.tmp")).with_c_bytes(|__path| {
            nix::fcntl::open(
                __path,
                nix::fcntl::OFlag::from_bits_retain(
                    ((::libc::O_RDWR | ::libc::O_CREAT) | ::libc::O_TRUNC),
                ),
                __mode,
            )
        }) {
            Ok(__ofd) => FdRegistry::register(__ofd),
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    if (fd < 0) {
        return 1;
    }
    let mut d: i32 = libcc2rs::c_fcntl((fd), (0), &Box::<[VaArg]>::from([(50).into()]));
    printf!(
        b"%d %d\n",
        ((d >= 50) as i32),
        libcc2rs::c_fcntl((d), (1), &Box::<[VaArg]>::from([]))
    );
    let mut e: i32 = libcc2rs::c_fcntl((fd), (1030), &Box::<[VaArg]>::from([(0).into()]));
    printf!(
        b"%d %d\n",
        ((e > fd) as i32),
        libcc2rs::c_fcntl((e), (1), &Box::<[VaArg]>::from([]))
    );
    let mut f: i32 = libcc2rs::c_dup((fd));
    printf!(
        b"%d\n",
        libcc2rs::c_fcntl((f), (1), &Box::<[VaArg]>::from([]))
    );
    printf!(
        b"%zd\n",
        match FdRegistry::with_fd((d), |__fd| {
            ((Ptr::<i8>::from_string_literal(b"shared")).to_any())
                .reinterpret_cast::<u8>()
                .with_slice((6_usize), |__buf| nix::unistd::write(__fd, __buf))
        }) {
            Ok(__n) => __n as isize,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    );
    printf!(
        b"%ld\n",
        (({
            let __whence = match (::libc::SEEK_CUR) {
                0 => nix::unistd::Whence::SeekSet,
                1 => nix::unistd::Whence::SeekCur,
                2 => nix::unistd::Whence::SeekEnd,
                __w => panic!("lseek: unsupported whence {__w}"),
            };
            match FdRegistry::with_fd((fd), |__fd| {
                nix::unistd::lseek(__fd, (0 as ::libc::off_t), __whence)
            }) {
                Ok(__off) => __off,
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        }) as i64)
    );
    let l: Value<Flock> = Rc::new(RefCell::new(<Flock>::zero_init()));
    {
        let mut __tmp_0 = { (l.as_pointer()).to_any() };
        (__tmp_0).memset((0) as u8, (32usize));
        ((__tmp_0).clone())
    };
    (*l.borrow_mut()).l_type = 1_i16;
    (*l.borrow_mut()).l_whence = 0_i16;
    (*l.borrow_mut()).l_len = (3 as ::libc::off_t);
    printf!(
        b"%d\n",
        libcc2rs::c_fcntl((fd), (6), &Box::<[VaArg]>::from([(l.as_pointer()).into(),]))
    );
    (*l.borrow_mut()).l_type = 0_i16;
    printf!(
        b"%d %d\n",
        libcc2rs::c_fcntl((fd), (5), &Box::<[VaArg]>::from([(l.as_pointer()).into(),])),
        ((({ (*l.borrow()).l_type } as i32) == 2) as i32)
    );
    let u: Value<Flock> = Rc::new(RefCell::new(
        ({
            let mut __record: Flock = <Flock>::zero_init();
            __record.l_type = 2_i16;
            __record
        }),
    ));
    printf!(
        b"%d\n",
        libcc2rs::c_fcntl((fd), (7), &Box::<[VaArg]>::from([(u.as_pointer()).into(),]))
    );
    printf!(
        b"%d %d\n",
        ((libcc2rs::c_dup2((fd), (fd)) == fd) as i32),
        libcc2rs::c_fcntl((fd), (0), &Box::<[VaArg]>::from([(-1_i32).into(),]))
    );
    FdRegistry::close((d));
    FdRegistry::close((e));
    FdRegistry::close((f));
    FdRegistry::close((fd));
    match (Ptr::<i8>::from_string_literal(b"cpp2rust_fcntl.tmp"))
        .with_c_bytes(|__path| nix::unistd::unlink(__path))
    {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
