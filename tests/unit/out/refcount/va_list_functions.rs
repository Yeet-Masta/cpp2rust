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
pub fn out_0(fmt: Ptr<i8>, __args: Box<[VaArg]>) {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let fmt: Value<Ptr<i8>> = Rc::new(RefCell::new(fmt));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    libcc2rs::c_vfprintf(
        libcc2rs::c_stdout(),
        ({ (*fmt.borrow()).clone() }),
        ({ (*ap.borrow()).clone() }),
    );
}
pub fn bounded_1(mut buf: Ptr<i8>, mut n: usize, f: Ptr<i8>, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let f: Value<Ptr<i8>> = Rc::new(RefCell::new(f));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    let copy: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    (*copy.borrow_mut()) = (*ap.borrow_mut()).clone();
    let mut need: i32 = libcc2rs::c_vsnprintf(
        (Ptr::<i8>::null()),
        (0_usize),
        ({ (*f.borrow()).clone() }),
        ({ (*copy.borrow()).clone() }),
    );
    let mut same: i32 = libcc2rs::c_vsnprintf(
        ((buf).clone()),
        (n),
        ({ (*f.borrow()).clone() }),
        ({ (*ap.borrow()).clone() }),
    );
    return if (need == same) { need } else { -1_i32 };
}
pub fn vlog_2(mut to: Ptr<CFile>, mut level: Ptr<i8>, mut f: Ptr<i8>, ap: Ptr<VaArg>) {
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(ap));
    fprintf!((to).clone(), b"[%s] ", (level).clone());
    libcc2rs::c_vfprintf(((to).clone()), ((f).clone()), ({ (*ap.borrow()).clone() }));
    {
        let __c = ('\n' as i32) as u8;
        match (to).write_stream(&[__c]) {
            1 => __c as i32,
            _ => -1,
        }
    };
}
pub fn info_3(f: Ptr<i8>, __args: Box<[VaArg]>) {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let f: Value<Ptr<i8>> = Rc::new(RefCell::new(f));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    ({
        vlog_2(
            libcc2rs::c_stdout(),
            Ptr::<i8>::from_string_literal(b"info"),
            { (*f.borrow()).clone() },
            { (*ap.borrow()).clone() },
        )
    });
}
pub fn allocated_4(f: Ptr<i8>, __args: Box<[VaArg]>) -> Ptr<i8> {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let f: Value<Ptr<i8>> = Rc::new(RefCell::new(f));
    let text: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    let mut len: i32 = {
        let mut __tmp_0 = { (*ap.borrow()).clone() };
        let __text =
            (*f.borrow()).with_c_bytes(|__fmt| libcc2rs::format_va(__fmt, ((__tmp_0).clone())));
        (text.as_pointer()).write(libcc2rs::c_string(&__text));
        __text.len() as i32
    };
    return if (len < 0) {
        Ptr::<i8>::null()
    } else {
        (*text.borrow()).clone()
    };
}
pub fn unbounded_5(mut buf: Ptr<i8>, f: Ptr<i8>, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let f: Value<Ptr<i8>> = Rc::new(RefCell::new(f));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    let mut len: i32 = libcc2rs::c_vsnprintf(
        ((buf).clone()),
        usize::MAX,
        ({ (*f.borrow()).clone() }),
        ({ (*ap.borrow()).clone() }),
    );
    return len;
}
pub fn to_fd_6(mut fd: i32, f: Ptr<i8>, __args: Box<[VaArg]>) {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let f: Value<Ptr<i8>> = Rc::new(RefCell::new(f));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    libcc2rs::c_vdprintf(
        (fd),
        ({ (*f.borrow()).clone() }),
        ({ (*ap.borrow()).clone() }),
    );
}
pub fn scan_7(mut s: Ptr<i8>, f: Ptr<i8>, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let f: Value<Ptr<i8>> = Rc::new(RefCell::new(f));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    let mut n: i32 = libcc2rs::c_vsscanf(
        ((s).clone()),
        ({ (*f.borrow()).clone() }),
        ({ (*ap.borrow()).clone() }),
    );
    return n;
}
pub fn scan_file_8(mut file: Ptr<CFile>, f: Ptr<i8>, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let f: Value<Ptr<i8>> = Rc::new(RefCell::new(f));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    let mut n: i32 = libcc2rs::c_vfscanf(
        ((file).clone()),
        ({ (*f.borrow()).clone() }),
        ({ (*ap.borrow()).clone() }),
    );
    return n;
}
pub fn prefixed_9(n: i32, __args: Box<[VaArg]>) {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let n: Value<i32> = Rc::new(RefCell::new(n));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    let mut sum: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i < (*n.borrow())) {
            'for_body: {
                sum += (*ap.borrow_mut()).arg::<i32>();
            }
            i.prefix_inc();
        }
    }
    let mut f: Ptr<i8> = (*ap.borrow_mut()).arg::<Ptr<i8>>();
    printf!(b"%d: ", sum);
    libcc2rs::c_vfprintf(
        libcc2rs::c_stdout(),
        ((f).clone()),
        ({ (*ap.borrow()).clone() }),
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({
        out_0(
            Ptr::<i8>::from_string_literal(b"%d %s %.2f %c%%\n"),
            Box::new([
                (1).into(),
                (Ptr::<i8>::from_string_literal(b"two")).into(),
                (3_f64).into(),
                ('4' as i32).into(),
            ]),
        )
    });
    ({
        out_0(
            Ptr::<i8>::from_string_literal(b"%5d|%-5d|%05d|%+d|%x|%#o\n"),
            Box::new([
                (1).into(),
                (2).into(),
                (3).into(),
                (4).into(),
                (255_u32).into(),
                (8_u32).into(),
            ]),
        )
    });
    ({
        out_0(
            Ptr::<i8>::from_string_literal(b"%ld %llu %hhd %zu\n"),
            Box::new([
                (-5_i64).into(),
                (18446744073709551615_u64).into(),
                (300).into(),
                (::std::mem::size_of::<i32>()).into(),
            ]),
        )
    });
    ({
        out_0(
            Ptr::<i8>::from_string_literal(b"%.3s|%*d|%-*s|\n"),
            Box::new([
                (Ptr::<i8>::from_string_literal(b"abcdef")).into(),
                (6).into(),
                (42).into(),
                (4).into(),
                (Ptr::<i8>::from_string_literal(b"x")).into(),
            ]),
        )
    });
    ({
        out_0(
            Ptr::<i8>::from_string_literal(b"%ls %s\n"),
            Box::new([
                (Ptr::<i32>::from_string_literal(&[
                    119 as i32, 105 as i32, 100 as i32, 101 as i32, 0 as i32,
                ]))
                .into(),
                (Ptr::<i8>::from_string_literal(b"bytes").reinterpret_cast::<u8>()).into(),
            ]),
        )
    });
    ({ out_0(Ptr::<i8>::from_string_literal(b"nothing\n"), Box::new([])) });
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new((0..8).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut len: i32 = ({
        bounded_1(
            buf.decay(),
            ::std::mem::size_of::<[i8; 8]>(),
            Ptr::<i8>::from_string_literal(b"%s-%05ld"),
            Box::new([
                (Ptr::<i8>::from_string_literal(b"abc")).into(),
                (42_i64).into(),
            ]),
        )
    });
    printf!(b"%d %s\n", len, buf.decay());
    ({
        info_3(
            Ptr::<i8>::from_string_literal(b"%s has %d items"),
            Box::new([(Ptr::<i8>::from_string_literal(b"list")).into(), (3).into()]),
        )
    });
    let text: Value<Ptr<i8>> = Rc::new(RefCell::new(
        ({
            allocated_4(
                Ptr::<i8>::from_string_literal(b"%d+%d=%d"),
                Box::new([(1).into(), (2).into(), (3).into()]),
            )
        }),
    ));
    {
        let mut __bytes = (*text.borrow()).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    libcc2rs::c_free(({ (*text.borrow()).to_any() }));
    if ({
        let __text = (Ptr::<i8>::from_string_literal(b"<%s>")).with_c_bytes(|__fmt| {
            libcc2rs::format_c(
                __fmt,
                &Box::<[VaArg]>::from([(Ptr::<i8>::from_string_literal(b"hello")).into()]),
            )
        });
        (text.as_pointer()).write(libcc2rs::c_string(&__text));
        __text.len() as i32
    } > 0)
    {
        {
            let mut __bytes = (*text.borrow()).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => 0,
                false => -1,
            }
        };
        libcc2rs::c_free(({ (*text.borrow()).to_any() }));
    }
    let big: Value<Box<[i8]>> = Rc::new(RefCell::new((0..32).map(|_| 0_i8).collect::<Box<[i8]>>()));
    len = ({
        unbounded_5(
            big.decay(),
            Ptr::<i8>::from_string_literal(b"%g %s"),
            Box::new([
                (0.5_f64).into(),
                (Ptr::<i8>::from_string_literal(b"end")).into(),
            ]),
        )
    });
    printf!(b"%d %s\n", len, big.decay());
    let seen: Value<i32> = Rc::new(RefCell::new(0));
    ({
        out_0(
            Ptr::<i8>::from_string_literal(b"abc%n def\n"),
            Box::new([(seen.as_pointer()).into()]),
        )
    });
    printf!(b"%d\n", (*seen.borrow()));
    libcc2rs::c_fflush((libcc2rs::c_stdout()));
    ({
        to_fd_6(
            1,
            Ptr::<i8>::from_string_literal(b"%s\n"),
            Box::new([(Ptr::<i8>::from_string_literal(b"direct")).into()]),
        )
    });
    let x: Value<i32> = Rc::new(RefCell::new(0_i32));
    let d: Value<f64> = Rc::new(RefCell::new(0_f64));
    let w: Value<Box<[i8]>> = Rc::new(RefCell::new((0..8).map(|_| 0_i8).collect::<Box<[i8]>>()));
    len = ({
        scan_7(
            Ptr::<i8>::from_string_literal(b"12 word 2.5"),
            Ptr::<i8>::from_string_literal(b"%d %7s %lf"),
            Box::new([
                (x.as_pointer()).into(),
                (w.decay()).into(),
                (d.as_pointer()).into(),
            ]),
        )
    });
    printf!(
        b"%d %d %s %.1f\n",
        len,
        (*x.borrow()),
        w.decay(),
        (*d.borrow())
    );
    let mut f: Ptr<CFile> = libcc2rs::c_tmpfile();
    match (Ptr::<i8>::from_string_literal(b"7,8"))
        .with_c_bytes(|__bytes| (f).write_stream(__bytes) == __bytes.len())
    {
        true => 0,
        false => -1,
    };
    (f).with_mut(|__f| __f.rewind());
    let y: Value<i32> = Rc::new(RefCell::new(0_i32));
    len = ({
        scan_file_8(
            (f).clone(),
            Ptr::<i8>::from_string_literal(b"%d,%d"),
            Box::new([(x.as_pointer()).into(), (y.as_pointer()).into()]),
        )
    });
    printf!(b"%d %d %d\n", len, (*x.borrow()), (*y.borrow()));
    libcc2rs::c_fclose(((f).clone()));
    ({
        prefixed_9(
            2,
            Box::new([
                (10).into(),
                (20).into(),
                (Ptr::<i8>::from_string_literal(b"%s %d\n")).into(),
                (Ptr::<i8>::from_string_literal(b"after")).into(),
                (30).into(),
            ]),
        )
    });
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
