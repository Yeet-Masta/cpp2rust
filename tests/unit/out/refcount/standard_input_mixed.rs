extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut f: Ptr<CFile> = match CFile::open(
        &(Ptr::<i8>::from_string_literal(b"c3.txt")).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"w")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    match (Ptr::<i8>::from_string_literal(b"12 ab\n34x\nlast line\n"))
        .with_c_bytes(|__bytes| (f).write_stream(__bytes) == __bytes.len())
    {
        true => 1,
        false => -1,
    };
    libcc2rs::c_fclose((f).clone());
    libcc2rs::c_freopen(
        Ptr::<i8>::from_string_literal(b"c3.txt"),
        Ptr::<i8>::from_string_literal(b"r"),
        libcc2rs::c_stdin(),
    );
    let n: Value<i32> = Rc::new(RefCell::new(0_i32));
    {
        libcc2rs::cin().with_mut(|__v: &mut Stream| __v.extract(&mut (*n.borrow_mut())));
    };
    let mut c: i32 = libcc2rs::c_stdin().getc();
    {
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put({ *n.borrow() }));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(c));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    libcc2rs::cin().with_mut(|__v: &mut Stream| __v.get());
    {
        libcc2rs::cin().with_mut(|__v: &mut Stream| __v.unget());
    };
    c = libcc2rs::c_stdin().getc();
    {
        match (
            match (
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(c as i8));
                    libcc2rs::cout()
                },
                { (libcc2rs::cin().with_mut(|__v: &mut Stream| __v.peek())) as i8 },
            ) {
                (__tmp_1, mut __tmp_2) => {
                    __tmp_1.with_mut(|__v: &mut Stream| __v.put(__tmp_2));
                    (__tmp_1).clone()
                }
            },
            { (libcc2rs::c_stdin().getc()) as i8 },
        ) {
            (__tmp_0, mut __tmp_3) => {
                __tmp_0.with_mut(|__v: &mut Stream| __v.put(__tmp_3));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    libcc2rs::c_fscanf(
        libcc2rs::c_stdin(),
        Ptr::<i8>::from_string_literal(b"%d"),
        &Box::<[VaArg]>::from([(n.as_pointer()).into()]),
    );
    let s: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_s = DestroyGuard::new(&s);
    {
        libcc2rs::cin().with_mut(|__v: &mut Stream| __v.extract_string(&mut (*s.borrow_mut())));
    };
    {
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put({ *n.borrow() }));
            };
            {
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&(*s.borrow()))));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        libcc2rs::cin().with_mut(|__v: &mut Stream| __v.ignore(1, -1));
    };
    {
        libcc2rs::cin().with_mut(|__v: &mut Stream| __v.get_line(&mut (*s.borrow_mut()), b'\n'));
    };
    {
        match (
            {
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&(*s.borrow()))));
                libcc2rs::cout()
            },
            { libcc2rs::c_stdin().getc() },
        ) {
            (__tmp_4, mut __tmp_5) => {
                __tmp_4.with_mut(|__v: &mut Stream| __v.put(__tmp_5));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    libcc2rs::cin().with_mut(|__v: &mut Stream| __v.clear(Stream::GOOD));
    {
        match (
            {
                let mut __tmp_7 = { libcc2rs::cin().with_mut(|__v: &mut Stream| __v.get()) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_7));
                libcc2rs::cout()
            },
            { (*libcc2rs::cin().upgrade().deref()).is_eof() },
        ) {
            (__tmp_6, mut __tmp_8) => {
                __tmp_6.with_mut(|__v: &mut Stream| __v.put(__tmp_8));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    match (Ptr::<i8>::from_string_literal(b"c3.txt")).with_c_os_str(|__path| {
        ::std::fs::remove_file(__path).or_else(|_| ::std::fs::remove_dir(__path))
    }) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
            -1
        }
    };
    0
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
