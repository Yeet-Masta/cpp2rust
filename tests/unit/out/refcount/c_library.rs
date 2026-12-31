extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn first_0() {
    printf!(b"exit 1\n");
}
pub fn second_1() {
    printf!(b"exit 2\n");
}
pub fn strings_2() {
    let text: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(
        b"  one, two,,three  \0",
    )));
    {
        let mut t: Ptr<i8> =
            libcc2rs::c_strtok((text.decay()), (Ptr::<i8>::from_string_literal(b" ,")));
        'loop_: while !(t).is_null() {
            'for_body: {
                printf!(b"[%s]", (t).clone());
            }
            t = libcc2rs::c_strtok((Ptr::<i8>::null()), (Ptr::<i8>::from_string_literal(b" ,")));
        }
    }
    printf!(b"\n");
    let line: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"a=1;b=2;;c=3\0")));
    let rest: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    {
        let mut t: Ptr<i8> = libcc2rs::c_strtok_r(
            (line.decay()),
            (Ptr::<i8>::from_string_literal(b";")),
            (rest.as_pointer()),
        );
        'loop_: while !(t).is_null() {
            'for_body: {
                printf!(b"<%s>", (t).clone());
            }
            t = libcc2rs::c_strtok_r(
                (Ptr::<i8>::null()),
                (Ptr::<i8>::from_string_literal(b";")),
                (rest.as_pointer()),
            );
        }
    }
    printf!(b"\n");
    let sep: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"x,,y\0")));
    let p: Value<Ptr<i8>> = Rc::new(RefCell::new(sep.decay()));
    let mut t: Ptr<i8> = Ptr::<i8>::null();
    'loop_: while (!(({
        t = libcc2rs::c_strsep((p.as_pointer()), (Ptr::<i8>::from_string_literal(b",")));
        (t).clone()
    })
    .is_null()))
    {
        printf!(b"(%s)", (t).clone());
    }
    printf!(b"\n");
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new((0..32).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut end: Ptr<i8> =
        libcc2rs::c_stpcpy((buf.decay()), (Ptr::<i8>::from_string_literal(b"hello")));
    libcc2rs::c_stpcpy(((end).clone()), (Ptr::<i8>::from_string_literal(b" world")));
    printf!(
        b"%s %d\n",
        buf.decay(),
        ((((end).clone() - buf.decay()) as i64) as i32)
    );
    end = libcc2rs::c_stpncpy(
        (buf.decay()),
        (Ptr::<i8>::from_string_literal(b"abc")),
        (6_usize),
    );
    printf!(
        b"%s %d %d\n",
        buf.decay(),
        ((((end).clone() - buf.decay()) as i64) as i32),
        ((*buf.borrow())[(5) as usize] as i32)
    );
    printf!(
        b"%d %d %d\n",
        ((libcc2rs::c_strnlen((Ptr::<i8>::from_string_literal(b"abcdef")), (3_usize))) as i32),
        ((libcc2rs::c_strnlen((Ptr::<i8>::from_string_literal(b"ab")), (9_usize))) as i32),
        ((libcc2rs::c_strcoll(
            (Ptr::<i8>::from_string_literal(b"a")),
            (Ptr::<i8>::from_string_literal(b"b"))
        ) < 0) as i32)
    );
    printf!(
        b"%s %s\n",
        libcc2rs::c_strcasestr(
            (Ptr::<i8>::from_string_literal(b"Hello World")),
            (Ptr::<i8>::from_string_literal(b"WORLD"))
        ),
        if (((elem!(
            libcc2rs::c_strchrnul((Ptr::<i8>::from_string_literal(b"abc")), ('x' as i32)),
            0
        )
        .read()) as i32)
            != 0)
        {
            Ptr::<i8>::from_string_literal(b"?")
        } else {
            Ptr::<i8>::from_string_literal(b"end")
        }
    );
    printf!(
        b"%d %d %d\n",
        libcc2rs::c_strncasecmp(
            (Ptr::<i8>::from_string_literal(b"ABC")),
            (Ptr::<i8>::from_string_literal(b"abd")),
            (2_usize)
        ),
        ((libcc2rs::c_strncasecmp(
            (Ptr::<i8>::from_string_literal(b"ABC")),
            (Ptr::<i8>::from_string_literal(b"abd")),
            (3_usize)
        ) < 0) as i32),
        libcc2rs::c_strncasecmp(
            (Ptr::<i8>::from_string_literal(b"a")),
            (Ptr::<i8>::from_string_literal(b"A")),
            (9_usize)
        )
    );
    let mut dup: Ptr<i8> =
        libcc2rs::c_strndup((Ptr::<i8>::from_string_literal(b"duplicate")), (3_usize));
    printf!(b"%s %s\n", (dup).clone(), libcc2rs::c_strerror((2)));
    libcc2rs::c_free(((dup).to_any()));
    {
        let mut __tmp_0 = { (buf.decay()).to_any() };
        (__tmp_0).memset(('z' as i32) as u8, (::std::mem::size_of::<[i8; 32]>()));
        ((__tmp_0).clone())
    };
    ((buf.decay()).to_any()).memset(0, (3_usize));
    printf!(
        b"%d %c %d\n",
        ((*buf.borrow())[(2) as usize] as i32),
        ((*buf.borrow())[(3) as usize] as i32),
        ((Ptr::<i8>::from_string_literal(b"ab")).to_any()).memcmp(
            &((Ptr::<i8>::from_string_literal(b"ab")).to_any()),
            (2_usize)
        )
    );
    end = {
        let mut __tmp_1 = { (buf.decay()).to_any() };
        (__tmp_1).memcpy(
            &((Ptr::<i8>::from_string_literal(b"1234")).to_any()),
            (4_usize),
        );
        (__tmp_1)
            .reinterpret_cast::<u8>()
            .offset((4_usize))
            .to_any()
    }
    .reinterpret_cast::<i8>();
    end.write(0_i8);
    printf!(
        b"%s %s\n",
        buf.decay(),
        libcc2rs::c_memmem(
            ((buf.decay()).to_any()),
            (4_usize),
            ((Ptr::<i8>::from_string_literal(b"23")).to_any()),
            (2_usize)
        )
        .reinterpret_cast::<i8>()
    );
    end = libcc2rs::c_memccpy(
        ((buf.decay()).to_any()),
        ((Ptr::<i8>::from_string_literal(b"k=v")).to_any()),
        ('=' as i32),
        (3_usize),
    )
    .reinterpret_cast::<i8>();
    end.write(0_i8);
    printf!(
        b"%s %d\n",
        buf.decay(),
        ((libcc2rs::c_strxfrm(
            (buf.decay()),
            (Ptr::<i8>::from_string_literal(b"xyz")),
            (::std::mem::size_of::<[i8; 32]>())
        )) as i32)
    );
}
pub fn numbers_3() {
    printf!(
        b"%d %ld %lld\n",
        (-5_i32).wrapping_abs(),
        (-6_i64).wrapping_abs(),
        (-7_i64).wrapping_abs()
    );
    printf!(
        b"%g %g\n",
        libcc2rs::c_strtod((Ptr::<i8>::from_string_literal(b"2.5e3x")), Ptr::null()),
        ((libcc2rs::c_strtod(
            (Ptr::<i8>::from_string_literal(b"0.125")),
            (Ptr::<Ptr<i8>>::null())
        )) as f64)
    );
    libcc2rs::c_srand((42_u32));
    let mut a: i32 = libcc2rs::c_rand();
    let mut b: i32 = libcc2rs::c_rand();
    libcc2rs::c_srand((42_u32));
    printf!(
        b"%d %d %d\n",
        ((a == libcc2rs::c_rand()) as i32),
        ((b == libcc2rs::c_rand()) as i32),
        a
    );
    libcc2rs::c_api::srandom((7_u32));
    printf!(b"%ld\n", libcc2rs::c_api::random());
    libcc2rs::c_srand48((3_i64));
    printf!(b"%g %ld\n", libcc2rs::c_drand48(), libcc2rs::c_lrand48());
    let seed: Value<u32> = Rc::new(RefCell::new(9_u32));
    let mut r: i32 = libcc2rs::c_rand_r((seed.as_pointer()));
    printf!(b"%d %u\n", r, (*seed.borrow()));
    let m: Value<AnyPtr> = Rc::new(RefCell::new((AnyPtr::default())));
    if (libcc2rs::c_posix_memalign((m.as_pointer()), (64_usize), (128_usize)) == 0) {
        {
            (*m.borrow()).memset((1) as u8, (128_usize));
            ({ (*m.borrow()).clone() })
        };
        libcc2rs::c_free(({ (*m.borrow()).clone() }));
    }
    let mut q: Ptr<i32> = libcc2rs::c_aligned_alloc(
        (16_usize),
        ((16_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize))),
    )
    .reinterpret_cast::<i32>();
    elem!(q, 3).write(4);
    printf!(b"%d\n", (elem!(q, 3).read()));
    libcc2rs::c_free(((q).to_any()));
    let d: Value<libcc2rs::DivResult<i32>> = Rc::new(RefCell::new(libcc2rs::DivResult {
        quot: (17) / (5),
        rem: (17) % (5),
    }));
    let l: Value<libcc2rs::DivResult<i64>> = Rc::new(RefCell::new(libcc2rs::DivResult {
        quot: (-17_i32 as i64) / (5_i64),
        rem: (-17_i32 as i64) % (5_i64),
    }));
    printf!(
        b"%d %d %ld %ld\n",
        { (*d.borrow()).quot },
        { (*d.borrow()).rem },
        { (*l.borrow()).quot },
        { (*l.borrow()).rem }
    );
}
pub fn characters_4() {
    let mut s: Ptr<i8> = Ptr::<i8>::from_string_literal(b"aZ5 _\t");
    {
        let mut p: Ptr<i8> = (s).clone();
        'loop_: while ((p.read()) != 0) {
            'for_body: {
                printf!(
                    b"%d%d%d%d%d%d%d%d ",
                    (!(!(libcc2rs::ctype::isalpha((((p.read()) as u8) as i32)) != 0)) as i32),
                    (!(!(libcc2rs::ctype::isdigit(((p.read()) as i32)) != 0)) as i32),
                    (!(!(libcc2rs::ctype::isspace(((p.read()) as i32)) != 0)) as i32),
                    (!(!(libcc2rs::ctype::isupper(((p.read()) as i32)) != 0)) as i32),
                    (!(!(libcc2rs::ctype::islower(((p.read()) as i32)) != 0)) as i32),
                    (!(!(libcc2rs::ctype::ispunct(((p.read()) as i32)) != 0)) as i32),
                    (!(!(libcc2rs::ctype::isxdigit(((p.read()) as i32)) != 0)) as i32),
                    (!(!(libcc2rs::ctype::isprint(((p.read()) as i32)) != 0)) as i32)
                );
            }
            p.postfix_inc();
        }
    }
    printf!(
        b"%c%c %d\n",
        libcc2rs::ctype::tolower(('Q' as i32)),
        if (0..=255).contains(&('q' as i32)) {
            (('q' as i32) as u8).to_ascii_uppercase() as i32
        } else {
            ('q' as i32)
        },
        libcc2rs::ctype::isalpha(('a' as i32))
    );
}
pub fn scanning_5() {
    let i: Value<i32> = Rc::new(RefCell::new(0_i32));
    let n: Value<i32> = Rc::new(RefCell::new(0));
    let u: Value<u32> = Rc::new(RefCell::new(0_u32));
    let l: Value<i64> = Rc::new(RefCell::new(0_i64));
    let h: Value<i16> = Rc::new(RefCell::new(0_i16));
    let f: Value<f32> = Rc::new(RefCell::new(0_f32));
    let d: Value<f64> = Rc::new(RefCell::new(0_f64));
    let w: Value<Box<[i8]>> = Rc::new(RefCell::new((0..16).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let c: Value<i8> = Rc::new(RefCell::new(0_i8));
    let set: Value<Box<[i8]>> = Rc::new(RefCell::new((0..16).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut count: i32 = libcc2rs::c_sscanf(
        (Ptr::<i8>::from_string_literal(b"12 0x1f -7 3 2.5 1e-3 word x")),
        (Ptr::<i8>::from_string_literal(b"%d %x %ld %hd %f %lf %15s %c")),
        &Box::<[VaArg]>::from([
            (i.as_pointer()).into(),
            (u.as_pointer()).into(),
            (l.as_pointer()).into(),
            (h.as_pointer()).into(),
            (f.as_pointer()).into(),
            (d.as_pointer()).into(),
            (w.decay()).into(),
            (c.as_pointer()).into(),
        ]),
    );
    printf!(
        b"%d: %d %u %ld %d %g %g %s %c\n",
        count,
        (*i.borrow()),
        (*u.borrow()),
        (*l.borrow()),
        ((*h.borrow()) as i32),
        ((*f.borrow()) as f64),
        (*d.borrow()),
        w.decay(),
        ((*c.borrow()) as i32)
    );
    count = libcc2rs::c_sscanf(
        (Ptr::<i8>::from_string_literal(b"key=value;123abc")),
        (Ptr::<i8>::from_string_literal(b"%15[^=]=%*[a-z];%3d%n")),
        &Box::<[VaArg]>::from([
            (set.decay()).into(),
            (i.as_pointer()).into(),
            (n.as_pointer()).into(),
        ]),
    );
    printf!(
        b"%d: %s %d %d\n",
        count,
        set.decay(),
        (*i.borrow()),
        (*n.borrow())
    );
    printf!(
        b"%d %d %d\n",
        libcc2rs::c_sscanf(
            (Ptr::<i8>::from_string_literal(b"")),
            (Ptr::<i8>::from_string_literal(b"%d")),
            &Box::<[VaArg]>::from([(i.as_pointer()).into(),])
        ),
        libcc2rs::c_sscanf(
            (Ptr::<i8>::from_string_literal(b"abc")),
            (Ptr::<i8>::from_string_literal(b"%d")),
            &Box::<[VaArg]>::from([(i.as_pointer()).into(),])
        ),
        libcc2rs::c_sscanf(
            (Ptr::<i8>::from_string_literal(b"5,6")),
            (Ptr::<i8>::from_string_literal(b"%d,%d")),
            &Box::<[VaArg]>::from([(i.as_pointer()).into(), (n.as_pointer()).into(),])
        )
    );
    count = libcc2rs::c_sscanf(
        (Ptr::<i8>::from_string_literal(b"077 0x10 9")),
        (Ptr::<i8>::from_string_literal(b"%i %i %i")),
        &Box::<[VaArg]>::from([
            (i.as_pointer()).into(),
            (n.as_pointer()).into(),
            ((u.as_pointer()).reinterpret_cast::<i32>()).into(),
        ]),
    );
    printf!(b"%d: %d %d\n", count, (*i.borrow()), (*n.borrow()));
    printf!(
        b"%d\n",
        libcc2rs::c_sscanf(
            (Ptr::<i8>::from_string_literal(b"10:20:30")),
            (Ptr::<i8>::from_string_literal(b"%d:%d:%*d")),
            &Box::<[VaArg]>::from([(i.as_pointer()).into(), (n.as_pointer()).into(),])
        )
    );
    printf!(
        b"%d %d\n",
        libcc2rs::c_sscanf(
            (Ptr::<i8>::from_string_literal(b"100%")),
            (Ptr::<i8>::from_string_literal(b"%d%%")),
            &Box::<[VaArg]>::from([(i.as_pointer()).into(),])
        ),
        (*i.borrow())
    );
}
pub fn files_6() {
    let mut f: Ptr<CFile> = libcc2rs::c_tmpfile();
    match (Ptr::<i8>::from_string_literal(b"first line\nsecond 42 3.5\n\nlast"))
        .with_c_bytes(|__bytes| (f).with_mut(|__f| __f.write(__bytes)) == __bytes.len())
    {
        true => 0,
        false => -1,
    };
    (f).with_mut(|__f| __f.rewind());
    let line: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let cap: Value<usize> = Rc::new(RefCell::new(0_usize));
    let mut len: isize = 0_isize;
    'loop_: while (({
        len = ((libcc2rs::c_getdelim((line.as_pointer()), (cap.as_pointer()), 10, ((f).clone())))
            as isize);
        len
    }) != (-1_i32 as isize))
    {
        printf!(b"%d ", (len as i32));
    }
    printf!(b"%s\n", (*line.borrow()).clone());
    libcc2rs::c_free(({ (*line.borrow()).to_any() }));
    printf!(b"%d ", (f).with(|__f| __f.eof) as i32);
    (f).with_mut(|__f| {
        __f.eof = false;
        __f.err = false;
    });
    printf!(b"%d\n", (f).with(|__f| __f.eof) as i32);
    (f).with_mut(|__f| __f.rewind());
    let mut c: i32 = (f).with_mut(|__f| __f.getc());
    (f).with_mut(|__f| __f.ungetc(('F' as i32)));
    printf!(b"%c %ld ", c, (f).with(|__f| __f.tell()));
    let word: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let i: Value<i32> = Rc::new(RefCell::new(0_i32));
    let d: Value<f64> = Rc::new(RefCell::new(0_f64));
    let mut count: i32 = libcc2rs::c_fscanf(
        ((f).clone()),
        (Ptr::<i8>::from_string_literal(b"%15s %*s %15s %d %lf")),
        &Box::<[VaArg]>::from([
            (word.decay()).into(),
            (word.decay()).into(),
            (i.as_pointer()).into(),
            (d.as_pointer()).into(),
        ]),
    );
    printf!(
        b"%d %s %d %g\n",
        count,
        word.decay(),
        (*i.borrow()),
        (*d.borrow())
    );
    let pos: Value<i64> = Rc::new(RefCell::new(0));
    {
        (pos.as_pointer()).write((f).with(|__f| __f.tell()));
        0
    };
    c = (f).with_mut(|__f| __f.getc());
    c = (f).with_mut(|__f| __f.getc());
    c = (f).with_mut(|__f| __f.getc());
    match libcc2rs::c_stdout().with_mut(|__f| __f.write(&[(c) as u8])) {
        1 => (c) as u8 as i32,
        _ => -1,
    };
    {
        let mut __tmp_2 = { (pos.as_pointer()) };
        match (f).with_mut(|__f| __f.seek((__tmp_2).read(), 0)) {
            -1 => -1,
            _ => 0,
        }
    };
    printf!(b" %d\n", (f).with_mut(|__f| __f.getc()));
    match (f).with_mut(|__f| __f.write(&[('!' as i32) as u8])) {
        1 => ('!' as i32) as u8 as i32,
        _ => -1,
    };
    libcc2rs::c_fclose(((f).clone()));
    let mut p: Ptr<CFile> = libcc2rs::c_popen(
        (Ptr::<i8>::from_string_literal(b"echo from shell; exit 3")),
        (Ptr::<i8>::from_string_literal(b"r")),
    );
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new((0..32).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        let mut __tmp_3 = { buf.decay() };
        if (::std::mem::size_of::<[i8; 32]>() as i32) <= 0 {
            Ptr::null()
        } else {
            let __max = ((::std::mem::size_of::<[i8; 32]>() as i32) - 1) as usize;
            let mut __dst = (__tmp_3).clone();
            let mut __count: usize = 0;
            let __failed = (p).with_mut(|__f| {
                let __prev_err = __f.err;
                __f.err = false;
                while __count < __max {
                    let __c = __f.getc();
                    if __c < 0 {
                        break;
                    }
                    __dst.write(__c as i8);
                    __dst += 1;
                    __count += 1;
                    if __c as u8 == b'\n' {
                        break;
                    }
                }
                let __read_err = __f.err;
                __f.err |= __prev_err;
                __read_err
            });
            if __failed || (__max > 0 && __count == 0) {
                Ptr::null()
            } else {
                __dst.write(0);
                ((__tmp_3).clone())
            }
        }
    };
    let mut status: i32 = libcc2rs::c_pclose(((p).clone()));
    printf!(b"%s%d\n", buf.decay(), status);
    libcc2rs::c_fflush((libcc2rs::c_stdout()));
    printf!(
        b"%d\n",
        libcc2rs::c_system((Ptr::<i8>::from_string_literal(b"exit 2")))
    );
    libcc2rs::c_setenv(
        (Ptr::<i8>::from_string_literal(b"CPP2RUST_X")),
        (Ptr::<i8>::from_string_literal(b"one")),
        (1),
    );
    libcc2rs::c_setenv(
        (Ptr::<i8>::from_string_literal(b"CPP2RUST_X")),
        (Ptr::<i8>::from_string_literal(b"two")),
        (0),
    );
    printf!(b"%s ", {
        use ::std::os::unix::ffi::OsStrExt;
        match (Ptr::<i8>::from_string_literal(b"CPP2RUST_X"))
            .with_c_bytes(|__name| ::std::env::var_os(::std::ffi::OsStr::from_bytes(__name)))
        {
            Some(__val) => Ptr::<i8>::alloc_c_str(__val.as_bytes()),
            None => Ptr::null(),
        }
    });
    libcc2rs::c_unsetenv((Ptr::<i8>::from_string_literal(b"CPP2RUST_X")));
    printf!(
        b"%d\n",
        ((({
            use ::std::os::unix::ffi::OsStrExt;
            match (Ptr::<i8>::from_string_literal(b"CPP2RUST_X"))
                .with_c_bytes(|__name| ::std::env::var_os(::std::ffi::OsStr::from_bytes(__name)))
            {
                Some(__val) => Ptr::<i8>::alloc_c_str(__val.as_bytes()),
                None => Ptr::null(),
            }
        })
        .is_null()) as i32)
    );
    libcc2rs::c_fflush((libcc2rs::c_stdout()));
    libcc2rs::c_dprintf(
        (1),
        (Ptr::<i8>::from_string_literal(b"direct %d\n")),
        &Box::<[VaArg]>::from([(5).into()]),
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    libcc2rs::c_atexit((FnPtr::<fn()>::new(first_0)));
    libcc2rs::c_atexit((FnPtr::<fn()>::new(second_1)));
    ({ strings_2() });
    ({ numbers_3() });
    ({ characters_4() });
    ({ scanning_5() });
    ({ files_6() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
