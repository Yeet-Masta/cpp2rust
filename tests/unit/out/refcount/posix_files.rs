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
    let dir: Value<Box<[i8]>> = Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        let mut __tmp_0 = { dir.decay() };
        let __b =
            (Ptr::<i8>::from_string_literal(b"/tmp/cpp2rust_posix_%d")).with_c_bytes(|__fmt| {
                libcc2rs::format_c(
                    __fmt,
                    &Box::<[VaArg]>::from([((::std::process::id() as i32) as i32).into()]),
                )
            });
        if (::std::mem::size_of::<[i8; 64]>()) > 0 {
            let __n = ::std::cmp::min(__b.len(), (::std::mem::size_of::<[i8; 64]>()) - 1);
            (__tmp_0).write_c_bytes(&__b[..__n]);
            elem!((__tmp_0), __n).write(0);
        }
        __b.len() as i32
    };
    match (dir.decay()).with_c_bytes(|__path| {
        nix::unistd::mkdir(__path, nix::sys::stat::Mode::from_bits_truncate((493_u32)))
    }) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    printf!(b"%d\n", libcc2rs::c_chdir((dir.decay())));
    let cwd: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..256).map(|_| 0_i8).collect::<Box<[i8]>>()));
    libcc2rs::c_getcwd((cwd.decay()), (::std::mem::size_of::<[i8; 256]>()));
    printf!(
        b"%d %d\n",
        {
            let mut __it1 = (cwd.decay()).to_c_string_iterator();
            let mut __it2 = (dir.decay()).to_c_string_iterator();
            loop {
                let __c1 = __it1.next();
                let __c2 = __it2.next();
                if __c1 != __c2 {
                    break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
                }
                if __c1.is_none() {
                    break 0;
                }
            }
        },
        ((((libcc2rs::c_getcwd((cwd.decay()), (3_usize))).is_null())
            && ((libcc2rs::cpp2rust_errno().read()) == libc::ERANGE)) as i32)
    );
    let mut own: Ptr<i8> = libcc2rs::c_getcwd((Ptr::<i8>::null()), (0_usize));
    printf!(b"%d\n", {
        let mut __it1 = (own).to_c_string_iterator();
        let mut __it2 = (dir.decay()).to_c_string_iterator();
        loop {
            let __c1 = __it1.next();
            let __c2 = __it2.next();
            if __c1 != __c2 {
                break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
            }
            if __c1.is_none() {
                break 0;
            }
        }
    });
    libcc2rs::c_free(((own).to_any()));
    let mut fd: i32 = {
        let __mode = match Box::<[VaArg]>::from([(420).into()]).first() {
            Some(__m) => nix::sys::stat::Mode::from_bits_truncate(i32::get(__m) as ::libc::mode_t),
            None => nix::sys::stat::Mode::empty(),
        };
        match (Ptr::<i8>::from_string_literal(b"a")).with_c_bytes(|__path| {
            nix::fcntl::open(
                __path,
                nix::fcntl::OFlag::from_bits_retain(
                    ((::libc::O_CREAT | ::libc::O_RDWR) | ::libc::O_TRUNC),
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
    match FdRegistry::with_fd((fd), |__fd| {
        ((Ptr::<i8>::from_string_literal(b"hello world")).to_any())
            .reinterpret_cast::<u8>()
            .with_slice((11_usize), |__buf| nix::unistd::write(__fd, __buf))
    }) {
        Ok(__n) => __n as isize,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    let mut copy: i32 = libcc2rs::c_dup((fd));
    printf!(
        b"%d %d\n",
        ((copy != fd) as i32),
        ((match FdRegistry::with_fd((copy), |__fd| {
            ((Ptr::<i8>::from_string_literal(b"!")).to_any())
                .reinterpret_cast::<u8>()
                .with_slice((1_usize), |__buf| nix::unistd::write(__fd, __buf))
        }) {
            Ok(__n) => __n as isize,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }) as i32)
    );
    FdRegistry::close((copy));
    printf!(b"%d\n", libcc2rs::c_fsync((fd)));
    FdRegistry::close((fd));
    match (Ptr::<i8>::from_string_literal(b"b")).with_c_bytes(|__path| nix::unistd::unlink(__path))
    {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    match (Ptr::<i8>::from_string_literal(b"s")).with_c_bytes(|__path| nix::unistd::unlink(__path))
    {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    match (Ptr::<i8>::from_string_literal(b"p")).with_c_bytes(|__path| nix::unistd::unlink(__path))
    {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    printf!(
        b"%d %d %d\n",
        libcc2rs::c_link(
            (Ptr::<i8>::from_string_literal(b"a")),
            (Ptr::<i8>::from_string_literal(b"b"))
        ),
        libcc2rs::c_symlink(
            (Ptr::<i8>::from_string_literal(b"a")),
            (Ptr::<i8>::from_string_literal(b"s"))
        ),
        (((libcc2rs::c_symlink(
            (Ptr::<i8>::from_string_literal(b"a")),
            (Ptr::<i8>::from_string_literal(b"s"))
        ) == -1_i32)
            && ((libcc2rs::cpp2rust_errno().read()) == libc::EEXIST)) as i32)
    );
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut n: isize = libcc2rs::c_readlink(
        (Ptr::<i8>::from_string_literal(b"s")),
        (buf.decay()),
        (::std::mem::size_of::<[i8; 64]>()),
    );
    (*buf.borrow_mut())[(n) as usize] = 0_i8;
    printf!(
        b"%s %d %d\n",
        buf.decay(),
        (n as i32),
        ((libcc2rs::c_readlink(
            (Ptr::<i8>::from_string_literal(b"a")),
            (buf.decay()),
            (4_usize)
        )) as i32)
    );
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    let ln: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_1 = { (st.as_pointer()) };
        match (Ptr::<i8>::from_string_literal(b"s")).with_c_bytes(nix::sys::stat::stat) {
            Ok(__s) => {
                (__tmp_1).with_mut(|__st| *__st = Stat::from_libc(&__s));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    libcc2rs::c_lstat((Ptr::<i8>::from_string_literal(b"s")), (ln.as_pointer()));
    printf!(
        b"%d %d %d %d\n",
        (((({ (*st.borrow()).st_mode }) & 61440_u32) == ((32768) as u32)) as i32),
        (((({ (*ln.borrow()).st_mode }) & 61440_u32) == ((40960) as u32)) as i32),
        ({ (*st.borrow()).st_nlink } as i32),
        ({ (*st.borrow()).st_size } as i32)
    );
    printf!(
        b"%d ",
        libcc2rs::c_truncate((Ptr::<i8>::from_string_literal(b"a")), (5 as ::libc::off_t))
    );
    {
        let mut __tmp_2 = { (st.as_pointer()) };
        match (Ptr::<i8>::from_string_literal(b"a")).with_c_bytes(nix::sys::stat::stat) {
            Ok(__s) => {
                (__tmp_2).with_mut(|__st| *__st = Stat::from_libc(&__s));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    printf!(b"%d\n", ({ (*st.borrow()).st_size } as i32));
    printf!(
        b"%d ",
        libcc2rs::c_chmod((Ptr::<i8>::from_string_literal(b"a")), (384_u32))
    );
    {
        let mut __tmp_3 = { (st.as_pointer()) };
        match (Ptr::<i8>::from_string_literal(b"a")).with_c_bytes(nix::sys::stat::stat) {
            Ok(__s) => {
                (__tmp_3).with_mut(|__st| *__st = Stat::from_libc(&__s));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    printf!(b"%o\n", ({ (*st.borrow()).st_mode } & 511_u32));
    let t: Value<Box<[libcc2rs::Timespec]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        ({
            let mut __record: libcc2rs::Timespec = Default::default();
            __record.tv_sec = (100 as ::libc::time_t);
            __record.tv_nsec = 5_i64;
            __record
        }),
        ({
            let mut __record: libcc2rs::Timespec = Default::default();
            __record.tv_sec = (200 as ::libc::time_t);
            __record.tv_nsec = 123456789_i64;
            __record
        }),
    ])));
    printf!(
        b"%d ",
        libcc2rs::c_utimensat(
            (-100_i32),
            (Ptr::<i8>::from_string_literal(b"a")),
            (t.decay()),
            (0)
        )
    );
    {
        let mut __tmp_4 = { (st.as_pointer()) };
        match (Ptr::<i8>::from_string_literal(b"a")).with_c_bytes(nix::sys::stat::stat) {
            Ok(__s) => {
                (__tmp_4).with_mut(|__st| *__st = Stat::from_libc(&__s));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    printf!(
        b"%ld %ld %ld %ld\n",
        ((field_ptr!(field_ptr!((st.as_pointer()), st_mtim), tv_sec).read()) as i64),
        (field_ptr!((st.as_pointer()), st_mtim).with(|__s| __s.tv_nsec) as i64),
        ((field_ptr!(field_ptr!((st.as_pointer()), st_atim), tv_sec).read()) as i64),
        (field_ptr!((st.as_pointer()), st_atim).with(|__s| __s.tv_nsec) as i64)
    );
    field!(field_ptr!((st.as_pointer()), st_mtim), tv_nsec).write(7_i64);
    field!(field_ptr!((st.as_pointer()), st_mtim), tv_sec).with_mut(|__v| __v.postfix_inc());
    let mut pt: Ptr<libcc2rs::Timespec> = (field_ptr!((st.as_pointer()), st_mtim));
    printf!(
        b"%ld %ld\n",
        (pt.with(|__s| __s.tv_nsec) as i64),
        (pt.with(|__s| __s.tv_sec) as i64)
    );
    printf!(
        b"%d %d %d\n",
        libcc2rs::c_access((Ptr::<i8>::from_string_literal(b"a")), (4)),
        libcc2rs::c_access((Ptr::<i8>::from_string_literal(b"zz")), (0)),
        (((libcc2rs::cpp2rust_errno().read()) == libc::ENOENT) as i32)
    );
    printf!(
        b"%d ",
        libcc2rs::c_mkfifo((Ptr::<i8>::from_string_literal(b"p")), (384_u32))
    );
    libcc2rs::c_lstat((Ptr::<i8>::from_string_literal(b"p")), (st.as_pointer()));
    printf!(
        b"%d\n",
        (((({ (*st.borrow()).st_mode }) & 61440_u32) == ((4096) as u32)) as i32)
    );
    printf!(
        b"%d %d %d\n",
        ((::std::process::id() as i32 > 0) as i32),
        ((::std::os::unix::process::parent_id() as i32 >= 0) as i32),
        ((nix::unistd::getuid().as_raw() == nix::unistd::geteuid().as_raw()) as i32)
    );
    match (Ptr::<i8>::from_string_literal(b"a")).with_c_bytes(|__path| nix::unistd::unlink(__path))
    {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    match (Ptr::<i8>::from_string_literal(b"b")).with_c_bytes(|__path| nix::unistd::unlink(__path))
    {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    match (Ptr::<i8>::from_string_literal(b"s")).with_c_bytes(|__path| nix::unistd::unlink(__path))
    {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    match (Ptr::<i8>::from_string_literal(b"p")).with_c_bytes(|__path| nix::unistd::unlink(__path))
    {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    libcc2rs::c_chdir((Ptr::<i8>::from_string_literal(b"/")));
    printf!(
        b"%d %d\n",
        match (dir.decay()).with_c_os_str(|__path| ::std::fs::remove_dir(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
                -1
            }
        },
        libcc2rs::c_chdir((dir.decay()))
    );
    let v: Value<libcc2rs::Statvfs> = Rc::new(RefCell::new(Default::default()));
    printf!(
        b"%d %d %d\n",
        libcc2rs::c_statvfs((Ptr::<i8>::from_string_literal(b"/")), (v.as_pointer())),
        (({ (*v.borrow()).f_blocks } > 0_u64) as i32),
        (({ (*v.borrow()).f_frsize } > 0_u64) as i32)
    );
    nix::sys::stat::umask(nix::sys::stat::Mode::from_bits_retain((18_u32))).bits();
    printf!(
        b"%o\n",
        nix::sys::stat::umask(nix::sys::stat::Mode::from_bits_retain((18_u32))).bits()
    );
    0
}
pub fn __cpp2rust_init_globals() {}
