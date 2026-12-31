extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn cmp_0(mut a: AnyPtr, mut b: AnyPtr) -> i32 {
    return ({ (a.reinterpret_cast::<i32>().read()) } - { (b.reinterpret_cast::<i32>().read()) });
}
pub fn show_1(mut node: AnyPtr, mut v: u32, mut depth: i32) {
    if ((v == ((1_i32) as u32)) || (v == ((3_i32) as u32))) {
        printf!(
            b"%d ",
            ((node.reinterpret_cast::<Ptr<i32>>().read()).read())
        );
    };
}
pub fn drop_2(mut p: AnyPtr) {
    libcc2rs::c_free(((p).clone()));
}
pub fn trees_3() {
    let root: Value<AnyPtr> = Rc::new(RefCell::new((AnyPtr::default())));
    let mut keys: [i32; 5] = [5, 2, 9, 2, 7];
    {
        let mut i: i32 = 0;
        'loop_: while (i < 5) {
            'for_body: {
                let mut k: Ptr<i32> =
                    libcc2rs::c_malloc((::std::mem::size_of::<i32>())).reinterpret_cast::<i32>();
                k.write(keys[(i) as usize]);
                let mut n: Ptr<Ptr<i32>> = {
                    let __compare = (FnPtr::<fn(AnyPtr, AnyPtr) -> i32>::new(cmp_0));
                    libcc2rs::c_tsearch(((k).to_any()), (root.as_pointer()), |__a, __b| {
                        __compare.call(__a, __b)
                    })
                }
                .reinterpret_cast::<Ptr<i32>>();
                if ({ (n.read()) } != { (k).clone() }) {
                    printf!(b"dup %d\n", ((n.read()).read()));
                    libcc2rs::c_free(((k).to_any()));
                }
            }
            i.postfix_inc();
        }
    }
    {
        let __action = (FnPtr::<fn(AnyPtr, u32, i32)>::new(show_1));
        libcc2rs::c_twalk(
            ({ (*root.borrow()).clone() }),
            |__node, __visit, __depth| __action.call(__node, __visit, __depth),
        )
    };
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().with_mut(|__f| __f.write(&__bytes)) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    let x: Value<i32> = Rc::new(RefCell::new(9));
    let mut f: Ptr<Ptr<i32>> = {
        let __compare = (FnPtr::<fn(AnyPtr, AnyPtr) -> i32>::new(cmp_0));
        libcc2rs::c_tfind(
            ((x.as_pointer()).to_any()),
            (root.as_pointer()),
            |__a, __b| __compare.call(__a, __b),
        )
    }
    .reinterpret_cast::<Ptr<i32>>();
    printf!(
        b"%d\n",
        if !(f).is_null() {
            ((f.read()).read())
        } else {
            -1_i32
        }
    );
    let mut old: Ptr<i32> = (f.read());
    printf!(
        b"%d\n",
        ((!(({
            let __compare = (FnPtr::<fn(AnyPtr, AnyPtr) -> i32>::new(cmp_0));
            libcc2rs::c_tdelete(
                ((x.as_pointer()).to_any()),
                (root.as_pointer()),
                |__a, __b| __compare.call(__a, __b),
            )
        })
        .is_null())) as i32)
    );
    libcc2rs::c_free(((old).to_any()));
    printf!(
        b"%d\n",
        ((({
            let __compare = (FnPtr::<fn(AnyPtr, AnyPtr) -> i32>::new(cmp_0));
            libcc2rs::c_tfind(
                ((x.as_pointer()).to_any()),
                (root.as_pointer()),
                |__a, __b| __compare.call(__a, __b),
            )
        })
        .is_null()) as i32)
    );
    {
        let __action = (FnPtr::<fn(AnyPtr, u32, i32)>::new(show_1));
        libcc2rs::c_twalk(
            ({ (*root.borrow()).clone() }),
            |__node, __visit, __depth| __action.call(__node, __visit, __depth),
        )
    };
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().with_mut(|__f| __f.write(&__bytes)) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    {
        let __free = (FnPtr::<fn(AnyPtr)>::new(drop_2));
        libcc2rs::c_tdestroy(({ (*root.borrow()).clone() }), |__key| __free.call(__key))
    };
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct node {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<node>,
    #[offset(8)]
    #[byte_size(8)]
    pub prev: Ptr<node>,
    #[offset(16)]
    pub v: i32,
}
pub fn lists_4() {
    let a: Value<node> = Rc::new(RefCell::new(node {
        next: Ptr::<node>::null(),
        prev: Ptr::<node>::null(),
        v: 1,
    }));
    let b: Value<node> = Rc::new(RefCell::new(node {
        next: Ptr::<node>::null(),
        prev: Ptr::<node>::null(),
        v: 2,
    }));
    let c: Value<node> = Rc::new(RefCell::new(node {
        next: Ptr::<node>::null(),
        prev: Ptr::<node>::null(),
        v: 3,
    }));
    libcc2rs::c_insque(((a.as_pointer()).to_any()), (AnyPtr::default()));
    libcc2rs::c_insque(((c.as_pointer()).to_any()), ((a.as_pointer()).to_any()));
    libcc2rs::c_insque(((b.as_pointer()).to_any()), ((a.as_pointer()).to_any()));
    {
        let mut n: Ptr<node> = (a.as_pointer());
        'loop_: while !(n).is_null() {
            'for_body: {
                printf!(b"%d ", n.with(|__s| __s.v));
            }
            n = n.with(|__s| __s.next.clone());
        }
    }
    libcc2rs::c_remque(((b.as_pointer()).to_any()));
    printf!(
        b"%d %d\n",
        { (*a.borrow()).next.clone() }.with(|__s| __s.v),
        { (*c.borrow()).prev.clone() }.with(|__s| __s.v)
    );
}
pub fn tables_5() {
    let mut names: [Ptr<i8>; 3] = [
        Ptr::<i8>::from_string_literal(b"one"),
        Ptr::<i8>::from_string_literal(b"two"),
        Ptr::<i8>::from_string_literal(b"three"),
    ];
    libcc2rs::c_hcreate((10_usize));
    {
        let mut i: i64 = 0_i64;
        'loop_: while (i < 3_i64) {
            'for_body: {
                let e: Value<TableEntry> = Rc::new(RefCell::new(
                    ({
                        let mut __record: TableEntry = <TableEntry>::zero_init();
                        __record.key = (names[(i) as usize]).clone();
                        __record.data = <AnyPtr>::from_int((i + 1_i64) as usize);
                        __record
                    }),
                ));
                if !(!(libcc2rs::c_hsearch(({ (*e.borrow()).clone() }), (1_u32))).is_null()) {
                    {
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"full")).to_c_u8_bytes();
                        __bytes.push(b'\n');
                        match libcc2rs::c_stdout().with_mut(|__f| __f.write(&__bytes))
                            == __bytes.len()
                        {
                            true => 0,
                            false => -1,
                        }
                    };
                }
            }
            i.postfix_inc();
        }
    }
    let q: Value<TableEntry> = Rc::new(RefCell::new(
        ({
            let mut __record: TableEntry = <TableEntry>::zero_init();
            __record.key = Ptr::<i8>::from_string_literal(b"two");
            __record.data = (AnyPtr::default());
            __record
        }),
    ));
    let mut r: Ptr<TableEntry> = libcc2rs::c_hsearch(({ (*q.borrow()).clone() }), (0_u32));
    printf!(
        b"%s %ld\n",
        r.with(|__s| __s.key.clone()),
        (r.with(|__s| __s.data.clone()).to_int() as i64)
    );
    (*q.borrow_mut()).key = Ptr::<i8>::from_string_literal(b"four");
    printf!(
        b"%d ",
        (((libcc2rs::c_hsearch(({ (*q.borrow()).clone() }), (0_u32))).is_null()) as i32)
    );
    printf!(
        b"%d\n",
        (((libcc2rs::cpp2rust_errno().read()) == libc::ESRCH) as i32)
    );
    libcc2rs::c_hdestroy();
}
pub fn only_txt_6(mut d: Ptr<libcc2rs::Dirent>) -> i32 {
    let mut e: Ptr<i8> = {
        let mut __tmp_0 = { array_field_ptr!(d, d_name) };
        let __t = ('.' as i32) as i8;
        match (__tmp_0)
            .to_c_string_iterator()
            .enumerate()
            .filter(|__e| __e.1 == __t)
            .last()
        {
            Some((__i, _)) => (__tmp_0).offset(__i),
            None => {
                if __t == 0 {
                    (__tmp_0).offset((__tmp_0).to_c_string_iterator().count())
                } else {
                    Ptr::null()
                }
            }
        }
    };
    return (((!(e).is_null())
        && (!({
            let mut __it1 = (e).to_c_string_iterator();
            let mut __it2 = (Ptr::<i8>::from_string_literal(b".txt")).to_c_string_iterator();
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
        } != 0))) as i32);
}
pub fn reverse_7(mut a: Ptr<Ptr<libcc2rs::Dirent>>, mut b: Ptr<Ptr<libcc2rs::Dirent>>) -> i32 {
    return {
        let mut __it1 = (array_field_ptr!((b.read()), d_name)).to_c_string_iterator();
        let mut __it2 = (array_field_ptr!((a.read()), d_name)).to_c_string_iterator();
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
pub fn dirs_8() {
    let dir: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"/tmp/dirXXXXXX\0")));
    if ((!(!(libcc2rs::c_mkdtemp((dir.decay()))).is_null()))
        || (libcc2rs::c_chdir((dir.decay())) != 0))
    {
        return;
    }
    let mut n: [Ptr<i8>; 3] = [
        Ptr::<i8>::from_string_literal(b"b.txt"),
        Ptr::<i8>::from_string_literal(b"a.txt"),
        Ptr::<i8>::from_string_literal(b"c.log"),
    ];
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                FdRegistry::close(
                    (libcc2rs::c_openat(
                        ::libc::AT_FDCWD,
                        ((n[(i) as usize]).clone()),
                        ::libc::O_CREAT | ::libc::O_WRONLY | ::libc::O_TRUNC,
                        &[VaArg::from((384_u32) as i32)],
                    )),
                );
            }
            i.postfix_inc();
        }
    }
    let l: Value<Ptr<Ptr<libcc2rs::Dirent>>> =
        Rc::new(RefCell::new(Ptr::<Ptr<libcc2rs::Dirent>>::null()));
    let mut k: i32 = libcc2rs::c_scandir(
        (Ptr::<i8>::from_string_literal(b".")),
        (l.as_pointer()),
        (FnPtr::<fn(Ptr<libcc2rs::Dirent>) -> i32>::new(only_txt_6)),
        (FnPtr::<fn(Ptr<Ptr<libcc2rs::Dirent>>, Ptr<Ptr<libcc2rs::Dirent>>) -> i32>::new(
            alphasort_pointer_9,
        )),
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < k) {
            'for_body: {
                printf!(
                    b"%s ",
                    array_field_ptr!((elem!((*l.borrow()), i).read()), d_name)
                );
                libcc2rs::c_free(({ (elem!((*l.borrow()), i).read()).to_any() }));
            }
            i.postfix_inc();
        }
    }
    libcc2rs::c_free(({ (*l.borrow()).to_any() }));
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().with_mut(|__f| __f.write(&__bytes)) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    k = libcc2rs::c_scandir(
        (Ptr::<i8>::from_string_literal(b".")),
        (l.as_pointer()),
        (FnPtr::<fn(Ptr<libcc2rs::Dirent>) -> i32>::new(only_txt_6)),
        (FnPtr::<fn(Ptr<Ptr<libcc2rs::Dirent>>, Ptr<Ptr<libcc2rs::Dirent>>) -> i32>::new(
            reverse_7,
        )),
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < k) {
            'for_body: {
                printf!(
                    b"%s ",
                    array_field_ptr!((elem!((*l.borrow()), i).read()), d_name)
                );
                libcc2rs::c_free(({ (elem!((*l.borrow()), i).read()).to_any() }));
            }
            i.postfix_inc();
        }
    }
    libcc2rs::c_free(({ (*l.borrow()).to_any() }));
    k = libcc2rs::c_scandir(
        (Ptr::<i8>::from_string_literal(b".")),
        (l.as_pointer()),
        (FnPtr::<fn(Ptr<libcc2rs::Dirent>) -> i32>::null()),
        (FnPtr::<fn(Ptr<Ptr<libcc2rs::Dirent>>, Ptr<Ptr<libcc2rs::Dirent>>) -> i32>::new(
            alphasort_pointer_9,
        )),
    );
    printf!(b"%d ", k);
    {
        let mut i: i32 = 0;
        'loop_: while (i < k) {
            'for_body: {
                libcc2rs::c_free(({ (elem!((*l.borrow()), i).read()).to_any() }));
            }
            i.postfix_inc();
        }
    }
    libcc2rs::c_free(({ (*l.borrow()).to_any() }));
    printf!(
        b"%d ",
        libcc2rs::c_scandir(
            (Ptr::<i8>::from_string_literal(b"/nonexistent")),
            (l.as_pointer()),
            (FnPtr::<fn(Ptr<libcc2rs::Dirent>) -> i32>::null()),
            (FnPtr::<fn(Ptr<Ptr<libcc2rs::Dirent>>, Ptr<Ptr<libcc2rs::Dirent>>) -> i32>::null())
        )
    );
    printf!(
        b"%d\n",
        (((libcc2rs::cpp2rust_errno().read()) == libc::ENOENT) as i32)
    );
    let mut d: Ptr<libcc2rs::CDir> =
        match (Ptr::<i8>::from_string_literal(b".")).with_c_bytes(|__path| {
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
    let mut c: i32 = 0;
    'loop_: while !((d).with(|__d| {
        let __i = __d.pos.get();
        if __i >= __d.entries.len() {
            Ptr::null()
        } else {
            __d.pos.set(__i + 1);
            let __e = &__d.entries[__i];
            Ptr::alloc(Dirent::from_entry(__e.0, &__e.1, __e.2))
        }
    }))
    .is_null()
    {
        c.postfix_inc();
    }
    (d).with(|__d| __d.pos.set(0));
    'loop_: while !((d).with(|__d| {
        let __i = __d.pos.get();
        if __i >= __d.entries.len() {
            Ptr::null()
        } else {
            __d.pos.set(__i + 1);
            let __e = &__d.entries[__i];
            Ptr::alloc(Dirent::from_entry(__e.0, &__e.1, __e.2))
        }
    }))
    .is_null()
    {
        c.postfix_inc();
    }
    printf!(b"%d\n", c);
    {
        (d).delete();
        0
    };
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                match (n[(i) as usize]).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
                    Ok(()) => 0,
                    Err(__e) => {
                        libcc2rs::cpp2rust_errno().write(__e as i32);
                        -1
                    }
                };
            }
            i.postfix_inc();
        }
    }
    if (libcc2rs::c_chdir((Ptr::<i8>::from_string_literal(b"/"))) != 0) {
        return;
    }
    match (dir.decay()).with_c_os_str(|__path| ::std::fs::remove_dir(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
            -1
        }
    };
}
pub fn users_10() {
    let mut g: Ptr<Group> = libcc2rs::c_getgrgid((0_u32));
    printf!(
        b"%s %u %d\n",
        g.with(|__s| __s.gr_name.clone()),
        g.with(|__s| __s.gr_gid),
        ((!((g.with(|__s| __s.gr_mem.clone())).is_null())) as i32)
    );
    printf!(
        b"%d ",
        libcc2rs::c_getgrnam((Ptr::<i8>::from_string_literal(b"root"))).with(|__s| __s.gr_gid)
    );
    printf!(
        b"%d\n",
        (((libcc2rs::c_getgrnam((Ptr::<i8>::from_string_literal(b"no-such-group")))).is_null())
            as i32)
    );
    printf!(
        b"%s ",
        libcc2rs::c_getpwnam((Ptr::<i8>::from_string_literal(b"root")))
            .with(|__s| __s.pw_dir.clone())
    );
    printf!(
        b"%d\n",
        (((libcc2rs::c_getpwnam((Ptr::<i8>::from_string_literal(b"no-such-user")))).is_null())
            as i32)
    );
    let gs: Value<Box<[u32]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_u32).collect::<Box<[u32]>>()));
    let mut n: i32 = libcc2rs::c_getgroups((0), (Ptr::<u32>::null()));
    printf!(
        b"%d\n",
        ((n == libcc2rs::c_getgroups((64), (gs.decay()))) as i32)
    );
}
pub fn strings_11() {
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new((0..8).map(|_| 0_i8).collect::<Box<[i8]>>()));
    printf!(
        b"%zu %s\n",
        libcc2rs::c_strlcpy(
            (b.decay()),
            (Ptr::<i8>::from_string_literal(b"abcdefghij")),
            (::std::mem::size_of::<[i8; 8]>())
        ),
        b.decay()
    );
    {
        let mut __tmp_1 = { b.decay() };
        let mut __s = (Ptr::<i8>::from_string_literal(b"ab")).to_c_u8_bytes();
        __s.push(0);
        (__tmp_1).write_c_bytes(&__s);
        ((__tmp_1).clone())
    };
    printf!(
        b"%zu %s\n",
        libcc2rs::c_strlcat(
            (b.decay()),
            (Ptr::<i8>::from_string_literal(b"cdefghij")),
            (::std::mem::size_of::<[i8; 8]>())
        ),
        b.decay()
    );
    let p: Value<i32> = Rc::new(RefCell::new(0_i32));
    let s: Value<i32> = Rc::new(RefCell::new(0_i32));
    let t: Value<Box<[i8]>> = Rc::new(RefCell::new((0..32).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        let mut __tmp_2 = { t.decay() };
        let mut __s = (libcc2rs::c_ecvt((-3.14159_f64), (4), (p.as_pointer()), (s.as_pointer())))
            .to_c_u8_bytes();
        __s.push(0);
        (__tmp_2).write_c_bytes(&__s);
        ((__tmp_2).clone())
    };
    printf!(
        b"%s %d %d\n",
        t.decay(),
        (*p.borrow()),
        (((*s.borrow()) != 0) as i32)
    );
    {
        let mut __tmp_3 = { t.decay() };
        let mut __s = (libcc2rs::c_fcvt((1234.5_f64), (2), (p.as_pointer()), (s.as_pointer())))
            .to_c_u8_bytes();
        __s.push(0);
        (__tmp_3).write_c_bytes(&__s);
        ((__tmp_3).clone())
    };
    printf!(b"%s %d %d\n", t.decay(), (*p.borrow()), (*s.borrow()));
    printf!(
        b"%s %s\n",
        libcc2rs::c_gcvt((0.1_f64), (6), (t.decay())),
        Ptr::<i8>::from_string_literal(b"x")
    );
    libcc2rs::c_putenv((e_12.with(|v| v.decay())));
    printf!(b"%s\n", {
        use ::std::os::unix::ffi::OsStrExt;
        match (Ptr::<i8>::from_string_literal(b"PV"))
            .with_c_bytes(|__name| ::std::env::var_os(::std::ffi::OsStr::from_bytes(__name)))
        {
            Some(__val) => Ptr::<i8>::alloc_c_str(__val.as_bytes()),
            None => Ptr::null(),
        }
    });
    libcc2rs::c_putenv((Ptr::<i8>::from_string_literal(b"PV")));
    printf!(
        b"%d\n",
        ((({
            use ::std::os::unix::ffi::OsStrExt;
            match (Ptr::<i8>::from_string_literal(b"PV"))
                .with_c_bytes(|__name| ::std::env::var_os(::std::ffi::OsStr::from_bytes(__name)))
            {
                Some(__val) => Ptr::<i8>::alloc_c_str(__val.as_bytes()),
                None => Ptr::null(),
            }
        })
        .is_null()) as i32)
    );
    let o: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"ro,size=10,bad=1\0")));
    let op: Value<Ptr<i8>> = Rc::new(RefCell::new(o.decay()));
    let v: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let tk: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"ro"),
        Ptr::<i8>::from_string_literal(b"size"),
        Ptr::<i8>::null(),
    ])));
    'loop_: while (((*op.borrow()).read()) != 0) {
        let mut i: i32 = libcc2rs::c_getsubopt((op.as_pointer()), (tk.decay()), (v.as_pointer()));
        printf!(
            b"%d %s\n",
            i,
            if !(*v.borrow()).is_null() {
                (*v.borrow()).clone()
            } else {
                Ptr::<i8>::from_string_literal(b"-")
            }
        );
    }
}
thread_local!(
    static e_12: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"PV=1=2\0")));
);
pub fn system__13() {
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    printf!(
        b"%d ",
        ((((libcc2rs::c_ttyname((0))).is_null()) || (true)) as i32)
    );
    printf!(b"%s\n", libcc2rs::c_ctermid((b.decay())));
    printf!(
        b"%d %s\n",
        ((libcc2rs::c_confstr((0_i32), (b.decay()), (::std::mem::size_of::<[i8; 64]>()))
            == ((b.decay()).to_c_string_iterator().count()).wrapping_add(1_usize)) as i32),
        b.decay()
    );
    let mut cwd: Ptr<i8> = libcc2rs::c_getcwd(Ptr::null(), 0);
    printf!(b"%s\n", (cwd).clone());
    libcc2rs::c_free(((cwd).to_any()));
    let r: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_u8; 16])));
    printf!(
        b"%zd %d\n",
        libcc2rs::c_getrandom(((r.decay()).to_any()), (16_usize), (0_u32)),
        libcc2rs::c_getentropy(((r.decay()).to_any()), (16_usize))
    );
    libcc2rs::c_openlog((Ptr::<i8>::from_string_literal(b"probe")), (1), (1 << 3));
    libcc2rs::c_syslog(
        (6),
        (Ptr::<i8>::from_string_literal(b"%s %d %m")),
        Box::<[VaArg]>::from([(Ptr::<i8>::from_string_literal(b"x")).into(), (3).into()]).iter(),
    );
    ({ closelog_foreign() });
    let mut fd: i32 = {
        let __mode = match Box::<[VaArg]>::from([]).first() {
            Some(__m) => nix::sys::stat::Mode::from_bits_truncate(i32::get(__m) as ::libc::mode_t),
            None => nix::sys::stat::Mode::empty(),
        };
        match (Ptr::<i8>::from_string_literal(b"/dev/null")).with_c_bytes(|__path| {
            nix::fcntl::open(
                __path,
                nix::fcntl::OFlag::from_bits_retain((::libc::O_RDWR)),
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
    printf!(b"%d ", libcc2rs::c_dup3((fd), (20), (::libc::O_CLOEXEC)));
    printf!(
        b"%d\n",
        libcc2rs::c_fcntl((20), (1), &Box::<[VaArg]>::from([]))
    );
    FdRegistry::close((20));
    FdRegistry::close((fd));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ trees_3() });
    ({ lists_4() });
    ({ tables_5() });
    ({ dirs_8() });
    ({ users_10() });
    ({ strings_11() });
    ({ system__13() });
    return 0;
}
pub fn alphasort_pointer_9(
    mut arg0: Ptr<Ptr<libcc2rs::Dirent>>,
    mut arg1: Ptr<Ptr<libcc2rs::Dirent>>,
) -> i32 {
    return libcc2rs::c_alphasort(((arg0).clone()), ((arg1).clone()));
}
::libcc2rs::foreign_function!(closelog_foreign = closelog() -> ());
pub fn __cpp2rust_init_globals() {}
