extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct item {
    #[offset(0)]
    pub key: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub name: Ptr<i8>,
}
pub fn by_key_0(mut a: AnyPtr, mut b: AnyPtr) -> i32 {
    let mut x: i32 = (a.reinterpret_cast::<item>()).with(|__s| __s.key);
    let mut y: i32 = (b.reinterpret_cast::<item>()).with(|__s| __s.key);
    return (((x > y) as i32) - ((x < y) as i32));
}
pub fn by_arg_1(mut a: AnyPtr, mut b: AnyPtr, mut arg: AnyPtr) -> i32 {
    let mut m: i32 = (arg.reinterpret_cast::<i32>().read());
    return ({ ({ (a.reinterpret_cast::<i32>().read()) } % { m }) } - {
        ({ (b.reinterpret_cast::<i32>().read()) } % { m })
    });
}
pub fn by_string_2(mut a: AnyPtr, mut b: AnyPtr) -> i32 {
    return {
        let mut __it1 = (a.reinterpret_cast::<Ptr<i8>>().read()).to_c_string_iterator();
        let mut __it2 = (b.reinterpret_cast::<Ptr<i8>>().read()).to_c_string_iterator();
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
    };
}
pub fn by_int_3(mut a: AnyPtr, mut b: AnyPtr) -> i32 {
    return ({ (a.reinterpret_cast::<i32>().read()) } - { (b.reinterpret_cast::<i32>().read()) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let items: Value<Box<[item]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        item {
            key: 3,
            name: Ptr::<i8>::from_string_literal(b"c"),
        },
        item {
            key: 1,
            name: Ptr::<i8>::from_string_literal(b"a"),
        },
        item {
            key: 3,
            name: Ptr::<i8>::from_string_literal(b"d"),
        },
        item {
            key: 2,
            name: Ptr::<i8>::from_string_literal(b"b"),
        },
        item {
            key: 1,
            name: Ptr::<i8>::from_string_literal(b"e"),
        },
    ])));
    {
        let __compare = (FnPtr::<fn(AnyPtr, AnyPtr) -> i32>::new(by_key_0));
        libcc2rs::c_sort(
            ((items.decay()).to_any()),
            (5_usize),
            (16usize),
            |__a, __b| __compare.call(__a, __b),
        )
    };
    {
        let mut i: i32 = 0;
        'loop_: while (i < 5) {
            'for_body: {
                printf!(b"%d%s ", { (*items.borrow())[(i) as usize].key }, {
                    (*items.borrow())[(i) as usize].name.clone()
                });
            }
            i.prefix_inc();
        }
    }
    let words: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"pear"),
        Ptr::<i8>::from_string_literal(b"apple"),
        Ptr::<i8>::from_string_literal(b"fig"),
        Ptr::<i8>::from_string_literal(b"date"),
        Ptr::<i8>::from_string_literal(b"cherry"),
        Ptr::<i8>::from_string_literal(b"banana"),
        Ptr::<i8>::from_string_literal(b"kiwi"),
    ])));
    {
        let __compare = (FnPtr::<fn(AnyPtr, AnyPtr) -> i32>::new(by_string_2));
        libcc2rs::c_sort(
            ((words.decay()).to_any()),
            (7_usize),
            (8usize),
            |__a, __b| __compare.call(__a, __b),
        )
    };
    {
        let mut i: i32 = 0;
        'loop_: while (i < 7) {
            'for_body: {
                printf!(b"%s ", ((*words.borrow())[(i) as usize]).clone());
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
    let ints: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        17, 4, 23, 8, 15, 42, 16, 0_i32,
    ])));
    let mod_: Value<i32> = Rc::new(RefCell::new(5));
    {
        let __arg = ((mod_.as_pointer()).to_any());
        let __compare = (FnPtr::<fn(AnyPtr, AnyPtr, AnyPtr) -> i32>::new(by_arg_1));
        libcc2rs::c_sort(
            ((ints.decay()).to_any()),
            (7_usize),
            (::std::mem::size_of::<i32>()),
            |__a, __b| __compare.call(__a, __b, __arg.clone()),
        )
    };
    {
        let mut i: i32 = 0;
        'loop_: while (i < 7) {
            'for_body: {
                printf!(b"%d ", (*ints.borrow())[(i) as usize]);
            }
            i.prefix_inc();
        }
    }
    let n: Value<usize> = Rc::new(RefCell::new(7_usize));
    let key: Value<i32> = Rc::new(RefCell::new(8));
    let mut p: Ptr<i32> = {
        let __compare = (FnPtr::<fn(AnyPtr, AnyPtr) -> i32>::new(by_int_3));
        libcc2rs::c_lfind(
            ((key.as_pointer()).to_any()),
            ((ints.decay()).to_any()),
            (n.as_pointer()).read(),
            (::std::mem::size_of::<i32>()),
            |__a, __b| __compare.call(__a, __b),
        )
    }
    .reinterpret_cast::<i32>();
    printf!(
        b"%d ",
        if !(p).is_null() {
            ((((p).clone() - ints.decay()) as i64) as i32)
        } else {
            -1_i32
        }
    );
    (*key.borrow_mut()) = 99;
    printf!(
        b"%d ",
        ((({
            let __compare = (FnPtr::<fn(AnyPtr, AnyPtr) -> i32>::new(by_int_3));
            libcc2rs::c_lfind(
                ((key.as_pointer()).to_any()),
                ((ints.decay()).to_any()),
                (n.as_pointer()).read(),
                (::std::mem::size_of::<i32>()),
                |__a, __b| __compare.call(__a, __b),
            )
        })
        .is_null()) as i32)
    );
    p = {
        let __compare = (FnPtr::<fn(AnyPtr, AnyPtr) -> i32>::new(by_int_3));
        libcc2rs::c_lsearch(
            ((key.as_pointer()).to_any()),
            ((ints.decay()).to_any()),
            (n.as_pointer()),
            (::std::mem::size_of::<i32>()),
            |__a, __b| __compare.call(__a, __b),
        )
    }
    .reinterpret_cast::<i32>();
    printf!(
        b"%d %zu %d\n",
        ((((p).clone() - ints.decay()) as i64) as i32),
        (*n.borrow()),
        (*ints.borrow())[(7) as usize]
    );
    let mut big: Ptr<i32> =
        libcc2rs::c_malloc(((5000_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize))))
            .reinterpret_cast::<i32>();
    let mut x: u32 = 1_u32;
    {
        let mut i: i32 = 0;
        'loop_: while (i < 5000) {
            'for_body: {
                x = ((x).wrapping_mul((1103515245_u32 as u32))).wrapping_add((12345_u32 as u32));
                elem!(big, i).write((((x >> 8) as i32) % 100000));
            }
            i.prefix_inc();
        }
    }
    {
        let __compare = (FnPtr::<fn(AnyPtr, AnyPtr) -> i32>::new(by_int_3));
        libcc2rs::c_sort(
            ((big).to_any()),
            (5000_usize),
            (::std::mem::size_of::<i32>()),
            |__a, __b| __compare.call(__a, __b),
        )
    };
    let mut ok: i32 = 1;
    {
        let mut i: i32 = 1;
        'loop_: while (i < 5000) {
            'for_body: {
                ok &= (((elem!(big, (i - 1)).read()) <= (elem!(big, i).read())) as i32);
            }
            i.prefix_inc();
        }
    }
    big = {
        let mut __tmp_0 = { (big).to_any() };
        match (6000_usize).checked_mul((::std::mem::size_of::<i32>())) {
            Some(__size) => libcc2rs::c_realloc(((__tmp_0).clone()), __size),
            None => {
                libcc2rs::cpp2rust_errno().write(::libc::ENOMEM);
                AnyPtr::default()
            }
        }
    }
    .reinterpret_cast::<i32>();
    printf!(
        b"%d %d %d\n",
        ok,
        (elem!(big, 0).read()),
        (elem!(big, 4999).read())
    );
    libcc2rs::c_free(((big).to_any()));
    printf!(
        b"%d\n",
        (((match (-1_i32 as usize).checked_mul((16_usize)) {
            Some(__size) => libcc2rs::c_realloc((AnyPtr::default()), __size),
            None => {
                libcc2rs::cpp2rust_errno().write(::libc::ENOMEM);
                AnyPtr::default()
            }
        })
        .is_null()) as i32)
    );
    let mut paths: [Ptr<i8>; 13] = [
        Ptr::<i8>::from_string_literal(b"/usr/lib"),
        Ptr::<i8>::from_string_literal(b"/usr/"),
        Ptr::<i8>::from_string_literal(b"usr"),
        Ptr::<i8>::from_string_literal(b"/"),
        Ptr::<i8>::from_string_literal(b"."),
        Ptr::<i8>::from_string_literal(b".."),
        Ptr::<i8>::from_string_literal(b""),
        Ptr::<i8>::from_string_literal(b"//"),
        Ptr::<i8>::from_string_literal(b"a//b//"),
        Ptr::<i8>::from_string_literal(b"/a"),
        Ptr::<i8>::from_string_literal(b"//a"),
        Ptr::<i8>::from_string_literal(b"a/b/c"),
        Ptr::<i8>::from_string_literal(b"///"),
    ];
    {
        let mut i: i32 = 0;
        'loop_: while (i < 13) {
            'for_body: {
                let b: Value<Box<[i8]>> =
                    Rc::new(RefCell::new((0..32).map(|_| 0_i8).collect::<Box<[i8]>>()));
                let d: Value<Box<[i8]>> =
                    Rc::new(RefCell::new((0..32).map(|_| 0_i8).collect::<Box<[i8]>>()));
                {
                    let mut __tmp_1 = { b.decay() };
                    let mut __s = (paths[(i) as usize]).to_c_u8_bytes();
                    __s.push(0);
                    (__tmp_1).write_c_bytes(&__s);
                    ((__tmp_1).clone())
                };
                {
                    let mut __tmp_2 = { d.decay() };
                    let mut __s = (paths[(i) as usize]).to_c_u8_bytes();
                    __s.push(0);
                    (__tmp_2).write_c_bytes(&__s);
                    ((__tmp_2).clone())
                };
                printf!(b"%s,", libcc2rs::c_basename((b.decay())));
                printf!(b"%s ", libcc2rs::c_dirname((d.decay())));
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
    let end: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut big_int: i64 = libcc2rs::c_strtol(
        (Ptr::<i8>::from_string_literal(b"-77x")),
        (end.as_pointer()),
        (10),
    );
    printf!(
        b"%jd %s %ju %jd\n",
        big_int,
        { (*end.borrow()).clone() },
        libcc2rs::c_strtoul(
            (Ptr::<i8>::from_string_literal(b"ff")),
            (Ptr::<Ptr<i8>>::null()),
            (16)
        ),
        (-3_i32 as i64).abs()
    );
    let u: Value<libcc2rs::Utsname> = Rc::new(RefCell::new(Default::default()));
    printf!(
        b"%d %s %d\n",
        libcc2rs::c_uname((u.as_pointer())),
        array_field_ptr!(u.as_pointer(), sysname),
        ((((array_elem!(u.as_pointer(), release, 0).read()) as i32) != 0) as i32)
    );
    let t: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    printf!(
        b"%d %d\n",
        {
            let mut __tmp_3 = { (t.as_pointer()) };
            match nix::time::clock_getres(nix::time::ClockId::from_raw((libc::CLOCK_MONOTONIC))) {
                Ok(__ts) => {
                    if !(__tmp_3).is_null() {
                        (__tmp_3).with_mut(|__t| {
                            __t.tv_sec = __ts.tv_sec() as i64;
                            __t.tv_nsec = __ts.tv_nsec() as i64;
                        });
                    }
                    0
                }
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        },
        (({ (*t.borrow()).tv_nsec } > 0_i64) as i32)
    );
    let dir: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(
        b"cpp2rust_dir_XXXXXX\0",
    )));
    printf!(
        b"%d ",
        ((libcc2rs::c_mkdtemp((dir.decay())) == dir.decay()) as i32)
    );
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    printf!(
        b"%d ",
        ((({
            let mut __tmp_4 = { (st.as_pointer()) };
            match (dir.decay()).with_c_bytes(nix::sys::stat::stat) {
                Ok(__s) => {
                    (__tmp_4).with_mut(|__st| *__st = Stat::from_libc(&__s));
                    0
                }
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        } == 0)
            && ((({ (*st.borrow()).st_mode }) & 61440_u32) == ((16384) as u32))) as i32)
    );
    printf!(
        b"%d\n",
        match (dir.decay()).with_c_os_str(|__path| ::std::fs::remove_dir(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
                -1
            }
        }
    );
    printf!(
        b"%d\n",
        ((({
            use ::std::os::unix::ffi::OsStrExt;
            match (Ptr::<i8>::from_string_literal(b"CPP2RUST_NOT_SET"))
                .with_c_bytes(|__name| ::std::env::var_os(::std::ffi::OsStr::from_bytes(__name)))
            {
                Some(__val) => Ptr::<i8>::alloc_c_str(__val.as_bytes()),
                None => Ptr::null(),
            }
        })
        .is_null()) as i32)
    );
    let fds: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..2).map(|_| 0_i32).collect::<Box<[i32]>>()));
    if ({
        let mut __tmp_5 = { fds.decay() };
        match nix::unistd::pipe() {
            Ok((__r, __w)) => {
                (__tmp_5).write(FdRegistry::register(__r));
                elem!((__tmp_5), 1).write(FdRegistry::register(__w));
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
    let a: Value<Box<[i8]>> = Rc::new(RefCell::new(vec![0i8; 4].into_boxed_slice()));
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new(vec![0i8; 8].into_boxed_slice()));
    let out: Value<Box<[libcc2rs::Iovec]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        ({
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (Ptr::<i8>::from_string_literal(b"hel")).to_any();
            __record.iov_len = 3_usize;
            __record
        }),
        ({
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (Ptr::<i8>::from_string_literal(b"lo, w")).to_any();
            __record.iov_len = 5_usize;
            __record
        }),
    ])));
    let in_: Value<Box<[libcc2rs::Iovec]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        ({
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (a.decay()).to_any();
            __record.iov_len = 3_usize;
            __record
        }),
        ({
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (b.decay()).to_any();
            __record.iov_len = 7_usize;
            __record
        }),
    ])));
    printf!(
        b"%zd ",
        libcc2rs::c_writev(({ (*fds.borrow())[(1) as usize] }), (out.decay()), (2))
    );
    printf!(
        b"%zd %s %s\n",
        libcc2rs::c_readv(({ (*fds.borrow())[(0) as usize] }), (in_.decay()), (2)),
        a.decay(),
        b.decay()
    );
    FdRegistry::close(({ (*fds.borrow())[(0) as usize] }));
    FdRegistry::close(({ (*fds.borrow())[(1) as usize] }));
    let mut fd: i32 = libcc2rs::c_openat(
        ::libc::AT_FDCWD,
        (Ptr::<i8>::from_string_literal(b"cpp2rust_uio.tmp")),
        ((::libc::O_RDWR | ::libc::O_CREAT) | ::libc::O_TRUNC),
        &Box::<[VaArg]>::from([(384).into()]),
    );
    let c: Value<Box<[i8]>> = Rc::new(RefCell::new(vec![0i8; 6].into_boxed_slice()));
    printf!(
        b"%zd ",
        libcc2rs::c_pwrite(
            (fd),
            ((Ptr::<i8>::from_string_literal(b"abcdef")).to_any()),
            (6_usize),
            (0 as ::libc::off_t)
        )
    );
    printf!(
        b"%zd ",
        libcc2rs::c_pwrite(
            (fd),
            ((Ptr::<i8>::from_string_literal(b"XY")).to_any()),
            (2_usize),
            (2 as ::libc::off_t)
        )
    );
    printf!(
        b"%zd %s %ld\n",
        libcc2rs::c_pread(
            (fd),
            ((c.decay()).to_any()),
            (5_usize),
            (1 as ::libc::off_t)
        ),
        c.decay(),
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
    FdRegistry::close((fd));
    match (Ptr::<i8>::from_string_literal(b"cpp2rust_uio.tmp"))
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
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
