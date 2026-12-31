extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn done_0(mut status: i32, mut arg: AnyPtr) {
    printf!(b"exit %d %s\n", status, arg.reinterpret_cast::<i8>());
    libcc2rs::c_fflush((libcc2rs::c_stdout()));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut d: Ptr<libcc2rs::CDir> =
        match (Ptr::<i8>::from_string_literal(b"/")).with_c_bytes(|__path| {
            nix::dir::Dir::open(
                __path,
                nix::fcntl::OFlag::O_RDONLY,
                nix::sys::stat::Mode::empty(),
            )
        }) {
            Ok(__dir) => Ptr::alloc(CDir::from_dir(__dir)),
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                Ptr::null()
            }
        };
    let a: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    let b: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_0 = { libcc2rs::c_dirfd(((d).clone())) };
        let mut __tmp_1 = { (a.as_pointer()) };
        match FdRegistry::with_fd((__tmp_0), |__fd| nix::sys::stat::fstat(__fd)) {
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
    {
        let mut __tmp_2 = { (b.as_pointer()) };
        match (Ptr::<i8>::from_string_literal(b"/")).with_c_bytes(nix::sys::stat::stat) {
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
    printf!(
        b"%d\n",
        (({ (*a.borrow()).st_ino } == { (*b.borrow()).st_ino }) as i32)
    );
    {
        (d).delete();
        0
    };
    let mut page: usize = ((libcc2rs::c_sysconf((30_i32))) as usize);
    let mut m: Ptr<i8> = libcc2rs::c_mmap(
        (AnyPtr::default()),
        (page),
        (1 | 2),
        (2 | 32),
        (-1_i32),
        (0 as ::libc::off_t),
    )
    .reinterpret_cast::<i8>();
    {
        let mut __s = (Ptr::<i8>::from_string_literal(b"hello")).to_c_u8_bytes();
        __s.push(0);
        (m).write_c_bytes(&__s);
        ((m).clone())
    };
    m = libcc2rs::c_mremap(
        ((m).to_any()),
        (page),
        ((3_usize).wrapping_mul(page)),
        (1),
        &Box::<[VaArg]>::from([]),
    )
    .reinterpret_cast::<i8>();
    elem!(m, (2_usize).wrapping_mul(page)).write((('x' as i32) as i8));
    printf!(
        b"%s %c\n",
        (m).clone(),
        ((elem!(m, (2_usize).wrapping_mul(page)).read()) as i32)
    );
    printf!(b"%d\n", 0);
    libcc2rs::c_munmap(((m).to_any()), ((3_usize).wrapping_mul(page)));
    let state: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..128).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut old: Ptr<i8> = libcc2rs::c_initstate(
        (1_u32),
        (state.decay()),
        (::std::mem::size_of::<[i8; 128]>()),
    );
    let mut r1: i64 = libcc2rs::c_api::random();
    let mut r2: i64 = libcc2rs::c_api::random();
    libcc2rs::c_setstate(((old).clone()));
    libcc2rs::c_api::random();
    libcc2rs::c_setstate((state.decay()));
    libcc2rs::c_api::srandom((1_u32));
    printf!(
        b"%d %d\n",
        ((libcc2rs::c_api::random() == r1) as i32),
        ((libcc2rs::c_api::random() == r2) as i32)
    );
    let word: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"secret\0")));
    {
        let mut __tmp_3 = { (word.decay()).to_any() };
        let __bytes = (__tmp_3).reinterpret_cast::<u8>();
        for __i in 0..(6_usize) {
            let __byte = __bytes.offset(__i);
            __byte.write(__byte.read() ^ 42);
        }
        ((__tmp_3).clone())
    };
    {
        let mut __tmp_4 = { (word.decay()).to_any() };
        let __bytes = (__tmp_4).reinterpret_cast::<u8>();
        for __i in 0..(6_usize) {
            let __byte = __bytes.offset(__i);
            __byte.write(__byte.read() ^ 42);
        }
        ((__tmp_4).clone())
    };
    printf!(
        b"%s %td\n",
        word.decay(),
        ({
            let mut __byte = ((word.decay()).to_any()).reinterpret_cast::<u8>();
            while __byte.read() != ('r' as i32) as u8 {
                __byte = __byte.offset(1);
            }
            __byte.to_any()
        }
        .reinterpret_cast::<i8>()
            - word.decay()) as i64
    );
    libcc2rs::c_fflush((libcc2rs::c_stdout()));
    let mut pid: i32 = libcc2rs::c_fork();
    if !(pid != 0) {
        let mut fd: i32 = libcc2rs::c_openat(
            ::libc::AT_FDCWD,
            (Ptr::<i8>::from_string_literal(b"/bin/echo")),
            (::libc::O_RDONLY),
            &Box::<[VaArg]>::from([]),
        );
        let args: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            Ptr::<i8>::from_string_literal(b"echo"),
            Ptr::<i8>::from_string_literal(b"from"),
            Ptr::<i8>::from_string_literal(b"fexecve"),
            Ptr::<i8>::null(),
        ])));
        let env: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            Ptr::<i8>::from_string_literal(b"A=1"),
            Ptr::<i8>::null(),
        ])));
        libcc2rs::c_execve(
            libcc2rs::c_string(format!("/proc/self/fd/{}", (fd)).as_bytes()),
            (args.decay()),
            (env.decay()),
            false,
        );
        libcc2rs::cpp2rust_quick_exit((9));
    }
    let status: Value<i32> = Rc::new(RefCell::new(0_i32));
    libcc2rs::c_waitpid((pid), (status.as_pointer()), (0));
    printf!(b"%d\n", (((*status.borrow()) & 65280) >> 8));
    libcc2rs::c_on_exit(
        (FnPtr::<fn(i32, AnyPtr)>::new(done_0)),
        ((Ptr::<i8>::from_string_literal(b"bye")).to_any()),
    );
    libcc2rs::cpp2rust_exit((0));
    0
}
pub fn __cpp2rust_init_globals() {}
