extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn on_error_0(mut path: Ptr<i8>, mut e: i32) -> i32 {
    printf!(b"%s %d\n", (path).clone(), ((e == libc::EACCES) as i32));
    return 0;
}
pub fn regexes_1() {
    let r: Value<Regex> = Rc::new(RefCell::new(<Regex>::zero_init()));
    let m: Value<Box<[Regmatch]>> = Rc::new(RefCell::new(
        (0..3)
            .map(|_| <Regmatch>::zero_init())
            .collect::<Box<[Regmatch]>>(),
    ));
    printf!(
        b"%d\n",
        libcc2rs::c_regcomp(
            (r.as_pointer()),
            (Ptr::<i8>::from_string_literal(b"([a-z]+)=([0-9]+)")),
            (1)
        )
    );
    printf!(b"%zu\n", { (*r.borrow()).re_nsub });
    let mut s: Ptr<i8> = Ptr::<i8>::from_string_literal(b"  key=42; other=7");
    'loop_: while (libcc2rs::c_regexec(
        (r.as_pointer()),
        ((s).clone()),
        (3_usize),
        (m.decay()),
        (0),
    ) == 0)
    {
        printf!(
            b"[%.*s|%.*s]\n",
            (({ (*m.borrow())[(1) as usize].rm_eo } - { (*m.borrow())[(1) as usize].rm_so })
                as i32),
            s.offset(({ (*m.borrow())[(1) as usize].rm_so }) as isize),
            (({ (*m.borrow())[(2) as usize].rm_eo } - { (*m.borrow())[(2) as usize].rm_so })
                as i32),
            s.offset(({ (*m.borrow())[(2) as usize].rm_so }) as isize)
        );
        s += { (*m.borrow())[(0) as usize].rm_eo };
    }
    printf!(
        b"%d\n",
        ((libcc2rs::c_regexec(
            (r.as_pointer()),
            (Ptr::<i8>::from_string_literal(b"none")),
            (0_usize),
            (Ptr::<Regmatch>::null()),
            (0)
        ) == (1_i32)) as i32)
    );
    libcc2rs::c_regfree((r.as_pointer()));
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut e: i32 = libcc2rs::c_regcomp(
        (r.as_pointer()),
        (Ptr::<i8>::from_string_literal(b"(")),
        (1),
    );
    let mut n: usize = libcc2rs::c_regerror(
        (e),
        (r.as_pointer()),
        (b.decay()),
        (::std::mem::size_of::<[i8; 64]>()),
    );
    printf!(b"%d %s %zu\n", ((e == (8_i32)) as i32), b.decay(), n);
}
pub fn maps_2() {
    let name: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"/tmp/mapXXXXXX\0")));
    let mut fd: i32 = libcc2rs::c_mkstemp((name.decay()));
    if (match FdRegistry::with_fd((fd), |__fd| {
        ((Ptr::<i8>::from_string_literal(b"hello world")).to_any())
            .reinterpret_cast::<u8>()
            .with_slice((11_usize), |__buf| nix::unistd::write(__fd, __buf))
    }) {
        Ok(__n) => __n as isize,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    } != 11_isize)
    {
        return;
    }
    let mut p: Ptr<i8> = libcc2rs::c_mmap(
        (AnyPtr::default()),
        (11_usize),
        (1 | 2),
        (1),
        (fd),
        (0 as ::libc::off_t),
    )
    .reinterpret_cast::<i8>();
    printf!(
        b"%d %.5s\n",
        ((p != (<AnyPtr>::from_int((-1_i32) as usize)).reinterpret_cast::<i8>()) as i32),
        (p).clone()
    );
    elem!(p, 0).write((('J' as i32) as i8));
    printf!(b"%d\n", libcc2rs::c_msync(((p).to_any()), (11_usize), (4)));
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 12])));
    printf!(
        b"%zd %s\n",
        libcc2rs::c_pread(
            (fd),
            ((b.decay()).to_any()),
            (11_usize),
            (0 as ::libc::off_t)
        ),
        b.decay()
    );
    {
        let mut __tmp_0 = { (p.offset((6) as isize)).to_any() };
        (__tmp_0).memcpy(
            &((Ptr::<i8>::from_string_literal(b"earth")).to_any()),
            (5_usize),
        );
        ((__tmp_0).clone())
    };
    printf!(b"%d\n", libcc2rs::c_munmap(((p).to_any()), (11_usize)));
    printf!(
        b"%zd %s\n",
        libcc2rs::c_pread(
            (fd),
            ((b.decay()).to_any()),
            (11_usize),
            (0 as ::libc::off_t)
        ),
        b.decay()
    );
    let mut q: Ptr<i8> = libcc2rs::c_mmap(
        (AnyPtr::default()),
        (5_usize),
        (1),
        (2),
        (fd),
        (0 as ::libc::off_t),
    )
    .reinterpret_cast::<i8>();
    printf!(b"%.5s\n", (q).clone());
    libcc2rs::c_munmap(((q).to_any()), (5_usize));
    let mut a: Ptr<i32> = libcc2rs::c_mmap(
        (AnyPtr::default()),
        ((4096 * 2) as usize),
        (1 | 2),
        (2 | 32),
        (-1_i32),
        (0 as ::libc::off_t),
    )
    .reinterpret_cast::<i32>();
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2048) {
            'for_body: {
                {
                    elem!(a, i).with_mut(|__v| *__v = *__v + i)
                };
            }
            i.postfix_inc();
        }
    }
    printf!(
        b"%d %d\n",
        (elem!(a, 2047).read()),
        ((((a.to_int() as u64) & 4095_u64) == 0_u64) as i32)
    );
    printf!(b"%d\n", 0);
    libcc2rs::c_munmap(((a).to_any()), (8192_usize));
    let mut f: AnyPtr = libcc2rs::c_mmap(
        (AnyPtr::default()),
        (0_usize),
        (1),
        (2),
        (fd),
        (0 as ::libc::off_t),
    );
    printf!(
        b"%d %d\n",
        ((f == (<AnyPtr>::from_int((-1_i32) as usize))) as i32),
        (((libcc2rs::cpp2rust_errno().read()) == libc::EINVAL) as i32)
    );
    FdRegistry::close((fd));
    match (name.decay()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
}
pub fn processes_3() {
    let __literal0: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| Ptr::<i8>::null())
            .collect::<Box<[Ptr<i8>]>>(),
    ));
    libcc2rs::c_fflush((libcc2rs::c_stdout()));
    let st: Value<i32> = Rc::new(RefCell::new(0_i32));
    let mut pid: i32 = ({ fork_foreign() });
    if (pid == 0) {
        let args: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            Ptr::<i8>::from_string_literal(b"sh"),
            Ptr::<i8>::from_string_literal(b"-c"),
            Ptr::<i8>::from_string_literal(b"echo $0 $X; exit 3"),
            Ptr::<i8>::from_string_literal(b"zero"),
            Ptr::<i8>::null(),
        ])));
        libcc2rs::c_setenv(
            (Ptr::<i8>::from_string_literal(b"X")),
            (Ptr::<i8>::from_string_literal(b"env")),
            (1),
        );
        libcc2rs::c_execv(
            (Ptr::<i8>::from_string_literal(b"sh")),
            (args.decay()),
            true,
        );
        libcc2rs::cpp2rust_quick_exit((9));
    }
    printf!(
        b"%d ",
        ((libcc2rs::c_waitpid((pid), (st.as_pointer()), (0)) == pid) as i32)
    );
    printf!(
        b"%d %d\n",
        ((((*st.borrow()) & 127) == 0) as i32),
        (((*st.borrow()) & 65280) >> 8)
    );
    libcc2rs::c_fflush((libcc2rs::c_stdout()));
    let p: Value<Box<[i32]>> = Rc::new(RefCell::new((0..2).map(|_| 0_i32).collect::<Box<[i32]>>()));
    if (libcc2rs::c_pipe2((p.decay()), (::libc::O_CLOEXEC)) != 0) {
        return;
    }
    if (({ fork_foreign() }) == 0) {
        libcc2rs::c_dup2(({ (*p.borrow())[(1) as usize] }), (1));
        libcc2rs::c_execl(
            (Ptr::<i8>::from_string_literal(b"/bin/echo")),
            (Ptr::<i8>::from_string_literal(b"echo")),
            &Box::<[VaArg]>::from([
                (Ptr::<i8>::from_string_literal(b"a")).into(),
                (Ptr::<i8>::from_string_literal(b"b")).into(),
                ((AnyPtr::default()).reinterpret_cast::<i8>()).into(),
            ]),
            false,
            false,
        );
        libcc2rs::cpp2rust_quick_exit((9));
    }
    FdRegistry::close(({ (*p.borrow())[(1) as usize] }));
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new((0..16).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut n: isize = {
        let mut __tmp_1 = { (b.decay()).to_any() };
        match FdRegistry::with_fd(({ (*p.borrow())[(0) as usize] }), |__fd| {
            (__tmp_1)
                .reinterpret_cast::<u8>()
                .with_slice_mut((16_usize), |__buf| nix::unistd::read(__fd, __buf))
        }) {
            Ok(__n) => __n as isize,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    printf!(b"%.*s", (n as i32), b.decay());
    libcc2rs::c_waitpid(-1, (st.as_pointer()), 0);
    printf!(b"%d\n", (*st.borrow()));
    libcc2rs::c_fflush((libcc2rs::c_stdout()));
    FdRegistry::close(({ (*p.borrow())[(0) as usize] }));
    if (({ fork_foreign() }) == 0) {
        let env: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            Ptr::<i8>::from_string_literal(b"Y=why"),
            Ptr::<i8>::null(),
        ])));
        libcc2rs::c_execl(
            (Ptr::<i8>::from_string_literal(b"/bin/sh")),
            (Ptr::<i8>::from_string_literal(b"sh")),
            &Box::<[VaArg]>::from([
                (Ptr::<i8>::from_string_literal(b"-c")).into(),
                (Ptr::<i8>::from_string_literal(b"echo $Y$X")).into(),
                (AnyPtr::default()).into(),
                (env.decay()).into(),
            ]),
            false,
            true,
        );
        libcc2rs::cpp2rust_quick_exit((9));
    }
    libcc2rs::c_waitpid(-1, (Ptr::<i32>::null()), 0);
    if (({ fork_foreign() }) == 0) {
        libcc2rs::send_signal((::std::process::id() as i32), (9));
    }
    libcc2rs::c_waitpid(-1, (st.as_pointer()), 0);
    printf!(
        b"%d %d\n",
        ((((((((*st.borrow()) & 127) + 1) as i8) as i32) >> 1) > 0) as i32),
        ((*st.borrow()) & 127)
    );
    printf!(b"%d ", libcc2rs::c_waitpid(-1, (Ptr::<i32>::null()), 0));
    printf!(
        b"%d\n",
        (((libcc2rs::cpp2rust_errno().read()) == libc::ECHILD) as i32)
    );
    printf!(
        b"%d ",
        libcc2rs::c_execv(
            (Ptr::<i8>::from_string_literal(b"/nonexistent")),
            ({
                *__literal0.borrow_mut() =
                    Box::<[_]>::from([Ptr::<i8>::from_string_literal(b"x"), Ptr::<i8>::null()]);
                (__literal0.decay())
            }),
            false
        )
    );
    printf!(
        b"%d\n",
        (((libcc2rs::cpp2rust_errno().read()) == libc::ENOENT) as i32)
    );
}
pub fn globs_4() {
    let dir: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"/tmp/globXXXXXX\0")));
    if !(!(libcc2rs::c_mkdtemp((dir.decay()))).is_null()) {
        return;
    }
    let mut d: i32 = {
        let __mode = match Box::<[VaArg]>::from([]).first() {
            Some(__m) => nix::sys::stat::Mode::from_bits_truncate(i32::get(__m) as ::libc::mode_t),
            None => nix::sys::stat::Mode::empty(),
        };
        match (dir.decay()).with_c_bytes(|__path| {
            nix::fcntl::open(
                __path,
                nix::fcntl::OFlag::from_bits_retain((::libc::O_RDONLY | 65536)),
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
    let mut names: [Ptr<i8>; 3] = [
        Ptr::<i8>::from_string_literal(b"b.c"),
        Ptr::<i8>::from_string_literal(b"a.c"),
        Ptr::<i8>::from_string_literal(b"x.h"),
    ];
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                FdRegistry::close(
                    (libcc2rs::c_openat(
                        (d),
                        ((names[(i) as usize]).clone()),
                        (::libc::O_CREAT | ::libc::O_WRONLY),
                        &Box::<[VaArg]>::from([(420).into()]),
                    )),
                );
            }
            i.postfix_inc();
        }
    }
    let s: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    printf!(
        b"%d %lld\n",
        libcc2rs::c_fstatat(
            (d),
            (Ptr::<i8>::from_string_literal(b"a.c")),
            (s.as_pointer()),
            (0)
        ),
        ({ (*s.borrow()).st_size } as i64)
    );
    printf!(
        b"%d ",
        libcc2rs::c_fstatat(
            (d),
            (Ptr::<i8>::from_string_literal(b"zz")),
            (s.as_pointer()),
            (0)
        )
    );
    printf!(
        b"%d\n",
        (((libcc2rs::cpp2rust_errno().read()) == libc::ENOENT) as i32)
    );
    let pat: Value<Box<[i8]>> = Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        let mut __tmp_2 = { pat.decay() };
        let __b = (Ptr::<i8>::from_string_literal(b"%s/*.c")).with_c_bytes(|__fmt| {
            libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(dir.decay()).into()]))
        });
        if (64_usize) > 0 {
            let __n = ::std::cmp::min(__b.len(), (64_usize) - 1);
            (__tmp_2).write_c_bytes(&__b[..__n]);
            elem!((__tmp_2), __n).write(0);
        }
        __b.len() as i32
    };
    let g: Value<Glob> = Rc::new(RefCell::new(<Glob>::zero_init()));
    (*g.borrow_mut()).gl_offs = 1_usize;
    printf!(
        b"%d %zu\n",
        libcc2rs::c_glob(
            (pat.decay()),
            (1 << 3),
            (FnPtr::<fn(Ptr<i8>, i32) -> i32>::new(on_error_0)),
            (g.as_pointer())
        ),
        { (*g.borrow()).gl_pathc }
    );
    {
        let mut __tmp_3 = { pat.decay() };
        let __b = (Ptr::<i8>::from_string_literal(b"%s/*.h")).with_c_bytes(|__fmt| {
            libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(dir.decay()).into()]))
        });
        if (64_usize) > 0 {
            let __n = ::std::cmp::min(__b.len(), (64_usize) - 1);
            (__tmp_3).write_c_bytes(&__b[..__n]);
            elem!((__tmp_3), __n).write(0);
        }
        __b.len() as i32
    };
    printf!(
        b"%d %zu\n",
        libcc2rs::c_glob(
            (pat.decay()),
            ((1 << 5) | (1 << 3)),
            (FnPtr::<fn(Ptr<i8>, i32) -> i32>::null()),
            (g.as_pointer())
        ),
        { (*g.borrow()).gl_pathc }
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < { (*g.borrow()).gl_pathc }) {
            'for_body: {
                printf!(b"%s\n", {
                    let mut __tmp_4 = {
                        (elem!(
                            { (*g.borrow()).gl_pathv.clone() },
                            (i).wrapping_add(1_usize)
                        )
                        .read())
                    };
                    let __t = ('/' as i32) as i8;
                    match (__tmp_4)
                        .to_c_string_iterator()
                        .enumerate()
                        .filter(|__e| __e.1 == __t)
                        .last()
                    {
                        Some((__i, _)) => (__tmp_4).offset(__i),
                        None => {
                            if __t == 0 {
                                (__tmp_4).offset((__tmp_4).to_c_string_iterator().count())
                            } else {
                                Ptr::null()
                            }
                        }
                    }
                });
            }
            i.postfix_inc();
        }
    }
    printf!(
        b"%d %d\n",
        (((elem!({ (*g.borrow()).gl_pathv.clone() }, 0).read()).is_null()) as i32),
        (((elem!({ (*g.borrow()).gl_pathv.clone() }, 4).read()).is_null()) as i32)
    );
    libcc2rs::c_globfree((g.as_pointer()));
    printf!(
        b"%d\n",
        ((libcc2rs::c_glob(
            (Ptr::<i8>::from_string_literal(b"/nonexistent*")),
            (0),
            (FnPtr::<fn(Ptr<i8>, i32) -> i32>::null()),
            (g.as_pointer())
        ) == 3) as i32)
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                ({ unlinkat_foreign(d, (names[(i) as usize]).clone(), 0) });
            }
            i.postfix_inc();
        }
    }
    FdRegistry::close((d));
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
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ regexes_1() });
    ({ maps_2() });
    ({ globs_4() });
    ({ processes_3() });
    return 0;
}
::libcc2rs::foreign_function!(fork_foreign = fork() -> i32 );
::libcc2rs::foreign_function!(unlinkat_foreign = unlinkat(a0: i32 , a1: Ptr< i8 > , a2: i32 , ) -> i32 );
pub fn __cpp2rust_init_globals() {}
