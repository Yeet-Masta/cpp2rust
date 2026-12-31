extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_close_0() {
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
    assert!((FdRegistry::close(({ (*fds.borrow())[(0) as usize] })) == 0));
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new((0..1).map(|_| 0_i8).collect::<Box<[i8]>>()));
    assert!(
        ({
            let mut __tmp_1 = { (buf.decay()).to_any() };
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
    assert!((FdRegistry::close(({ (*fds.borrow())[(1) as usize] })) == 0));
}
pub fn test_lseek_1() {
    let mut path: Ptr<i8> = Ptr::<i8>::from_string_literal(b"cpp2rust_lseek_test.tmp");
    let mut fp: Ptr<CFile> = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"wb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    match (Ptr::<i8>::from_string_literal(b"hello world"))
        .with_c_bytes(|__bytes| (fp).with_mut(|__f| __f.write(__bytes)) == __bytes.len())
    {
        true => 0,
        false => -1,
    };
    assert!((libcc2rs::c_fclose(((fp).clone())) == 0));
    fp = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"rb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    let mut fd: i32 = (fp).with(|__f| __f.fd);
    assert!(
        ({
            let __whence = match (::libc::SEEK_END) {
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
        } == (11 as ::libc::off_t))
    );
    assert!(
        ({
            let __whence = match (::libc::SEEK_SET) {
                0 => nix::unistd::Whence::SeekSet,
                1 => nix::unistd::Whence::SeekCur,
                2 => nix::unistd::Whence::SeekEnd,
                __w => panic!("lseek: unsupported whence {__w}"),
            };
            match FdRegistry::with_fd((fd), |__fd| {
                nix::unistd::lseek(__fd, (6 as ::libc::off_t), __whence)
            }) {
                Ok(__off) => __off,
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        } == (6 as ::libc::off_t))
    );
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 8])));
    assert!(
        ({
            let mut __tmp_2 = { (buf.decay()).to_any() };
            match FdRegistry::with_fd((fd), |__fd| {
                (__tmp_2)
                    .reinterpret_cast::<u8>()
                    .with_slice_mut((5_usize), |__buf| nix::unistd::read(__fd, __buf))
            }) {
                Ok(__n) => __n as isize,
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        } == 5_isize)
    );
    assert!(
        (((buf.decay()).to_any()).memcmp(
            &((Ptr::<i8>::from_string_literal(b"world")).to_any()),
            (5_usize)
        ) == 0)
    );
    assert!((libcc2rs::c_fclose(((fp).clone())) == 0));
    match (path).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
}
pub fn test_read_2() {
    let mut path: Ptr<i8> = Ptr::<i8>::from_string_literal(b"cpp2rust_read_test.tmp");
    let mut fp: Ptr<CFile> = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"wb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    match (Ptr::<i8>::from_string_literal(b"hello world"))
        .with_c_bytes(|__bytes| (fp).with_mut(|__f| __f.write(__bytes)) == __bytes.len())
    {
        true => 0,
        false => -1,
    };
    assert!((libcc2rs::c_fclose(((fp).clone())) == 0));
    fp = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"rb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    let mut fd: i32 = (fp).with(|__f| __f.fd);
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 16])));
    assert!(
        ({
            let mut __tmp_3 = { (buf.decay()).to_any() };
            match FdRegistry::with_fd((fd), |__fd| {
                (__tmp_3)
                    .reinterpret_cast::<u8>()
                    .with_slice_mut((16_usize), |__buf| nix::unistd::read(__fd, __buf))
            }) {
                Ok(__n) => __n as isize,
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        } == 11_isize)
    );
    assert!(
        (((buf.decay()).to_any()).memcmp(
            &((Ptr::<i8>::from_string_literal(b"hello world")).to_any()),
            (11_usize)
        ) == 0)
    );
    assert!((libcc2rs::c_fclose(((fp).clone())) == 0));
    match (path).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
}
pub fn test_unlink_3() {
    let mut path: Ptr<i8> = Ptr::<i8>::from_string_literal(b"cpp2rust_unlink_test.tmp");
    let mut fp: Ptr<CFile> = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"wb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    assert!((libcc2rs::c_fclose(((fp).clone())) == 0));
    assert!(
        (match (path).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == 0)
    );
    assert!(
        (match (path).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == -1_i32)
    );
}
pub fn test_pipe_4() {
    let fds: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..2).map(|_| 0_i32).collect::<Box<[i32]>>()));
    assert!(
        ({
            let mut __tmp_4 = { fds.decay() };
            match nix::unistd::pipe() {
                Ok((__r, __w)) => {
                    (__tmp_4).write(FdRegistry::register(__r));
                    elem!((__tmp_4), 1).write(FdRegistry::register(__w));
                    0
                }
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        } == 0)
    );
    let mut msg: Ptr<i8> = Ptr::<i8>::from_string_literal(b"world");
    assert!(
        ({
            let mut __tmp_5 = { (msg).to_any() };
            match FdRegistry::with_fd(({ (*fds.borrow())[(1) as usize] }), |__fd| {
                (__tmp_5)
                    .reinterpret_cast::<u8>()
                    .with_slice((5_usize), |__buf| nix::unistd::write(__fd, __buf))
            }) {
                Ok(__n) => __n as isize,
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        } == 5_isize)
    );
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 8])));
    assert!(
        ({
            let mut __tmp_6 = { (buf.decay()).to_any() };
            match FdRegistry::with_fd(({ (*fds.borrow())[(0) as usize] }), |__fd| {
                (__tmp_6)
                    .reinterpret_cast::<u8>()
                    .with_slice_mut((8_usize), |__buf| nix::unistd::read(__fd, __buf))
            }) {
                Ok(__n) => __n as isize,
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        } == 5_isize)
    );
    assert!((((buf.decay()).to_any()).memcmp(&((msg).to_any()), (5_usize)) == 0));
    assert!((FdRegistry::close(({ (*fds.borrow())[(1) as usize] })) == 0));
    assert!(
        ({
            let mut __tmp_7 = { (buf.decay()).to_any() };
            match FdRegistry::with_fd(({ (*fds.borrow())[(0) as usize] }), |__fd| {
                (__tmp_7)
                    .reinterpret_cast::<u8>()
                    .with_slice_mut((8_usize), |__buf| nix::unistd::read(__fd, __buf))
            }) {
                Ok(__n) => __n as isize,
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        } == 0_isize)
    );
    assert!((FdRegistry::close(({ (*fds.borrow())[(0) as usize] })) == 0));
}
pub fn test_ftruncate_5() {
    let mut path: Ptr<i8> = Ptr::<i8>::from_string_literal(b"cpp2rust_ftruncate_test.tmp");
    let mut fp: Ptr<CFile> = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"wb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    match (Ptr::<i8>::from_string_literal(b"hello world"))
        .with_c_bytes(|__bytes| (fp).with_mut(|__f| __f.write(__bytes)) == __bytes.len())
    {
        true => 0,
        false => -1,
    };
    libcc2rs::c_fflush(((fp).clone()));
    let mut fd: i32 = (fp).with(|__f| __f.fd);
    assert!(
        (match FdRegistry::with_fd((fd), |__fd| nix::unistd::ftruncate(
            __fd,
            (5 as ::libc::off_t)
        )) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        } == 0)
    );
    assert!((libcc2rs::c_fclose(((fp).clone())) == 0));
    fp = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"rb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!((!((fp).is_null())));
    fd = (fp).with(|__f| __f.fd);
    assert!(
        ({
            let __whence = match (::libc::SEEK_END) {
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
        } == (5 as ::libc::off_t))
    );
    assert!((libcc2rs::c_fclose(((fp).clone())) == 0));
    match (path).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
}
pub fn test_open_6() {
    let mut fd: i32 = {
        let __mode = match Box::<[VaArg]>::from([(420).into()]).first() {
            Some(__m) => nix::sys::stat::Mode::from_bits_truncate(i32::get(__m) as ::libc::mode_t),
            None => nix::sys::stat::Mode::empty(),
        };
        match (Ptr::<i8>::from_string_literal(b"/dev/null")).with_c_bytes(|__path| {
            nix::fcntl::open(__path, nix::fcntl::OFlag::from_bits_retain((0)), __mode)
        }) {
            Ok(__ofd) => FdRegistry::register(__ofd),
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    assert!((fd >= -1_i32));
    if (fd >= 0) {
        FdRegistry::close((fd));
    }
    fd = {
        let __mode = match Box::<[VaArg]>::from([]).first() {
            Some(__m) => nix::sys::stat::Mode::from_bits_truncate(i32::get(__m) as ::libc::mode_t),
            None => nix::sys::stat::Mode::empty(),
        };
        match (Ptr::<i8>::from_string_literal(b"/dev/null")).with_c_bytes(|__path| {
            nix::fcntl::open(__path, nix::fcntl::OFlag::from_bits_retain((0)), __mode)
        }) {
            Ok(__ofd) => FdRegistry::register(__ofd),
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    assert!((fd >= -1_i32));
    if (fd >= 0) {
        FdRegistry::close((fd));
    }
}
pub fn test_fcntl_7() {
    assert!((libcc2rs::c_fcntl((0), (1), &Box::<[VaArg]>::from([])) >= -1_i32));
    let mut duped: i32 = libcc2rs::c_fcntl((0), (0), &Box::<[VaArg]>::from([(100).into()]));
    assert!((duped >= -1_i32));
    if (duped >= 0) {
        FdRegistry::close((duped));
    }
}
pub fn test_ioctl_8() {
    let arg: Value<i32> = Rc::new(RefCell::new(0));
    assert!(
        (libcc2rs::c_ioctl(
            (0),
            (0_u64),
            &Box::<[VaArg]>::from([(arg.as_pointer()).into(),])
        ) >= -1_i32)
    );
}
pub fn test_isatty_9() {
    printf!(
        b"%d\n",
        match FdRegistry::with_fd((0), |__fd| nix::unistd::isatty(__fd)) {
            Ok(__tty) => __tty as i32,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                0
            }
        }
    );
}
pub fn test_geteuid_10() {
    printf!(b"%u\n", nix::unistd::geteuid().as_raw());
}
pub fn test_gethostname_11() {
    let name: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..256).map(|_| 0_i8).collect::<Box<[i8]>>()));
    assert!(
        ({
            let mut __tmp_8 = { name.decay() };
            match nix::unistd::gethostname() {
                Ok(__name) => {
                    let __bytes = __name.as_encoded_bytes();
                    let __n = __bytes
                        .len()
                        .min((::std::mem::size_of::<[i8; 256]>()).saturating_sub(1));
                    if (::std::mem::size_of::<[i8; 256]>()) > 0 {
                        (__tmp_8).write_c_bytes(&__bytes[..__n]);
                        elem!((__tmp_8), __n).write(0);
                    }
                    0
                }
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        } == 0)
    );
    printf!(b"%s\n", name.decay());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_close_0() });
    ({ test_lseek_1() });
    ({ test_read_2() });
    ({ test_unlink_3() });
    ({ test_pipe_4() });
    ({ test_ftruncate_5() });
    ({ test_open_6() });
    ({ test_fcntl_7() });
    ({ test_ioctl_8() });
    ({ test_isatty_9() });
    ({ test_geteuid_10() });
    ({ test_gethostname_11() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
