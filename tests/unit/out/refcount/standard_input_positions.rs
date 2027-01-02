extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct __mbstate_t {
    #[offset(0)]
    pub __count: i32,
    #[offset(4)]
    pub __value: u32,
}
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
        &(Ptr::<i8>::from_string_literal(b"d6.txt")).to_c_u8_bytes(),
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
        Ptr::<i8>::from_string_literal(b"d6.txt"),
        Ptr::<i8>::from_string_literal(b"r"),
        libcc2rs::c_stdin(),
    );
    let p: Value<i64> = Rc::new(RefCell::new(
        libcc2rs::cin().with_mut(|__v: &mut Stream| __v.read_position()),
    ));
    {
        {
            let mut __tmp_0 = { { *p.borrow() } };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_0));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        libcc2rs::cin().with_mut(|__v: &mut Stream| __v.seek_read(0_i64, 2));
    };
    let end: Value<i64> = Rc::new(RefCell::new(
        libcc2rs::cin().with_mut(|__v: &mut Stream| __v.read_position()),
    ));
    {
        match (
            {
                {
                    let mut __tmp_2 = { { *end.borrow() } };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_2));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    libcc2rs::cout()
                }
            },
            { (libcc2rs::c_stdin()).with(|__f| __f.tell()) },
        ) {
            (__tmp_1, mut __tmp_3) => {
                __tmp_1.with_mut(|__v: &mut Stream| __v.put(__tmp_3));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        (*end.borrow_mut()) += 2_i64;
    };
    {
        (*end.borrow_mut()) -= 1_i64;
    };
    {
        {
            let mut __tmp_4 = { ({ *end.borrow() }) - ({ *p.borrow() }) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_4));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        let mut __tmp_5 = { 3_i64 };
        libcc2rs::cin().with_mut(|__v: &mut Stream| __v.seek_read(__tmp_5, 0));
    };
    {
        match (
            match (
                {
                    let mut __tmp_8 =
                        { (libcc2rs::cin().with_mut(|__v: &mut Stream| __v.get())) as i8 };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_8));
                    libcc2rs::cout()
                },
                { libcc2rs::cin().with_mut(|__v: &mut Stream| __v.read_position()) },
            ) {
                (__tmp_7, mut __tmp_9) => {
                    __tmp_7.with_mut(|__v: &mut Stream| __v.put(__tmp_9));
                    (__tmp_7).clone()
                }
            },
            { (libcc2rs::c_stdin().getc()) as i8 },
        ) {
            (__tmp_6, mut __tmp_10) => {
                __tmp_6.with_mut(|__v: &mut Stream| __v.put(__tmp_10));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        match (
            {
                let mut __tmp_12 = {
                    (({ (*libcc2rs::cerr().upgrade().deref()).flags() }) & (Stream::UNITBUF)) != 0
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_12));
                libcc2rs::cout()
            },
            { (({ (*libcc2rs::clog().upgrade().deref()).flags() }) & (Stream::UNITBUF)) != 0 },
        ) {
            (__tmp_11, mut __tmp_13) => {
                __tmp_11.with_mut(|__v: &mut Stream| __v.put(__tmp_13));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let a: Value<libcc2rs::DivResult<i64>> = Rc::new(RefCell::new(libcc2rs::DivResult {
        quot: (17_i64) / (5_i64),
        rem: (17_i64) % (5_i64),
    }));
    let b: Value<libcc2rs::DivResult<i64>> = Rc::new(RefCell::new(libcc2rs::DivResult {
        quot: (-17_i64) / (5_i64),
        rem: (-17_i64) % (5_i64),
    }));
    {
        {
            {
                {
                    {
                        let mut __tmp_14 = { { (*a.borrow()).quot } };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_14));
                    };
                    {
                        let mut __tmp_15 = { { (*a.borrow()).rem } };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_15));
                    }
                };
                {
                    let mut __tmp_16 = { { (*b.borrow()).quot } };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_16));
                }
            };
            {
                let mut __tmp_17 = { { (*b.borrow()).rem } };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_17));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    match (Ptr::<i8>::from_string_literal(b"d6.txt")).with_c_os_str(|__path| {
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
