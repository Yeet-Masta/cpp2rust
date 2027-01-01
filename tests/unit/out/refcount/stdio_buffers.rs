extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn size_of_0(mut name: Ptr<i8>) -> i64 {
    let mut f: Ptr<CFile> = match CFile::open(
        &(name).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"r")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    match (f).with_mut(|__f| __f.seek(0_i64, ::libc::SEEK_END)) {
        -1 => -1,
        _ => 0,
    };
    let mut size: i64 = (f).with(|__f| __f.tell());
    libcc2rs::c_fclose((f).clone());
    return size;
}
pub fn at_exit_1() {
    printf!(b"handler\n");
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let name: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(
        b"/tmp/cpp2rust_bufXXXXXX\0",
    )));
    let mut fd: i32 = libcc2rs::c_mkstemp(name.decay());
    let mut f: Ptr<CFile> = Ptr::alloc(CFile::new(fd));
    match (Ptr::<i8>::from_string_literal(b"hello"))
        .with_c_bytes(|__bytes| (f).write_stream(__bytes) == __bytes.len())
    {
        true => 1,
        false => -1,
    };
    printf!(
        b"%ld %ld\n",
        { size_of_0(name.decay(),) },
        (f).with(|__f| __f.tell())
    );
    libcc2rs::c_fflush((f).clone());
    printf!(b"%ld\n", { size_of_0(name.decay(),) });
    {
        let mut i: i32 = 0;
        'loop_: while i < 5000 {
            'for_body: {
                {
                    let __c = (('a' as i32) + (i % 26)) as u8;
                    match (f).write_stream(&[__c]) {
                        1 => __c as i32,
                        _ => -1,
                    }
                };
            }
            i.prefix_inc();
        }
    }
    printf!(b"%ld\n", { size_of_0(name.decay(),) });
    (f).with_mut(|__f| __f.rewind());
    printf!(b"%ld\n", { size_of_0(name.decay(),) });
    printf!(
        b"%c%c %ld\n",
        (f).getc(),
        (f).getc(),
        (f).with(|__f| __f.tell())
    );
    match (f).with_mut(|__f| __f.seek(0_i64, ::libc::SEEK_CUR)) {
        -1 => -1,
        _ => 0,
    };
    match (Ptr::<i8>::from_string_literal(b"XY"))
        .with_c_bytes(|__bytes| (f).write_stream(__bytes) == __bytes.len())
    {
        true => 1,
        false => -1,
    };
    match (f).with_mut(|__f| __f.seek(0_i64, ::libc::SEEK_SET)) {
        -1 => -1,
        _ => 0,
    };
    let line: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 10])));
    printf!(b"%s\n", {
        let mut __tmp_0 = { line.decay() };
        if (8) <= 0 {
            Ptr::null()
        } else {
            let __max = ((8) - 1) as usize;
            let mut __dst = (__tmp_0).clone();
            let mut __count: usize = 0;
            let __prev_err = (f).with_mut(|__f| ::std::mem::take(&mut __f.err));
            while __count < __max {
                let __c = (f).getc();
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
            let __failed = (f).with_mut(|__f| {
                let __read_err = __f.err;
                __f.err |= __prev_err;
                __read_err
            });
            if __failed || (__max > 0 && __count == 0) {
                Ptr::null()
            } else {
                __dst.write(0);
                (__tmp_0).clone()
            }
        }
    });
    (f).with_mut(|__f| __f.ungetc('!' as i32));
    printf!(b"%c%c\n", (f).getc(), (f).getc());
    match (f).with_mut(|__f| __f.seek(100_i64, ::libc::SEEK_SET)) {
        -1 => -1,
        _ => 0,
    };
    printf!(b"%c %ld\n", (f).getc(), (f).with(|__f| __f.tell()));
    match (f).with_mut(|__f| __f.seek(-1_i32 as i64, ::libc::SEEK_END)) {
        -1 => -1,
        _ => 0,
    };
    printf!(
        b"%c %d %d %ld\n",
        (f).getc(),
        (f).getc(),
        ((f).with(|__f| __f.eof) as i32 != 0) as i32,
        (f).with(|__f| __f.tell())
    );
    libcc2rs::cpp2rust_errno().write(0);
    printf!(
        b"%d",
        match (f).with_mut(|__f| __f.seek(0_i64, 77)) {
            -1 => -1,
            _ => 0,
        }
    );
    printf!(
        b" %d\n",
        ((libcc2rs::cpp2rust_errno().read()) == libc::EINVAL) as i32
    );
    libcc2rs::c_fclose((f).clone());
    f = match CFile::open(
        &(name.decay()).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"w")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    printf!(b"%d\n", libcc2rs::c_setvbuf((f).clone(), 1));
    match (Ptr::<i8>::from_string_literal(b"abc"))
        .with_c_bytes(|__bytes| (f).write_stream(__bytes) == __bytes.len())
    {
        true => 1,
        false => -1,
    };
    printf!(b"%ld ", { size_of_0(name.decay(),) });
    match (Ptr::<i8>::from_string_literal(b"d\ne"))
        .with_c_bytes(|__bytes| (f).write_stream(__bytes) == __bytes.len())
    {
        true => 1,
        false => -1,
    };
    printf!(b"%ld\n", { size_of_0(name.decay(),) });
    libcc2rs::c_setvbuf((f).clone(), 2);
    match (Ptr::<i8>::from_string_literal(b"fgh"))
        .with_c_bytes(|__bytes| (f).write_stream(__bytes) == __bytes.len())
    {
        true => 1,
        false => -1,
    };
    printf!(b"%ld\n", { size_of_0(name.decay(),) });
    libcc2rs::c_fclose((f).clone());
    printf!(b"%ld\n", { size_of_0(name.decay(),) });
    f = match CFile::open(
        &(name.decay()).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"rbe")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    printf!(
        b"%d\n",
        ((libcc2rs::c_fcntl((f).with(|__f| __f.fd), 1, Box::<[VaArg]>::from([])) & 1) != 0) as i32
    );
    let c: Value<i8> = Rc::new(RefCell::new(0_i8));
    (f).getc();
    printf!(
        b"%zd\n",
        libcc2rs::c_read((f).with(|__f| __f.fd), (c.as_pointer()).to_any(), 1_usize)
    );
    libcc2rs::c_fflush((f).clone());
    printf!(
        b"%zd %c\n",
        libcc2rs::c_read((f).with(|__f| __f.fd), (c.as_pointer()).to_any(), 1_usize),
        (*c.borrow()) as i32
    );
    libcc2rs::c_fclose((f).clone());
    libcc2rs::cpp2rust_errno().write(0);
    printf!(
        b"%d %d\n",
        ((match CFile::open(
            &(name.decay()).to_c_u8_bytes(),
            &(Ptr::<i8>::from_string_literal(b"q")).to_c_u8_bytes()
        ) {
            Some(__f) => Ptr::alloc(__f),
            None => Ptr::null(),
        })
        .is_null()) as i32,
        ((libcc2rs::cpp2rust_errno().read()) == libc::EINVAL) as i32
    );
    f = match CFile::open(
        &(name.decay()).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"r?")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    printf!(b"%d\n", (!((f).is_null())) as i32);
    f = libcc2rs::c_freopen(
        name.decay(),
        Ptr::<i8>::from_string_literal(b"a"),
        (f).clone(),
    );
    match (Ptr::<i8>::from_string_literal(b"end"))
        .with_c_bytes(|__bytes| (f).write_stream(__bytes) == __bytes.len())
    {
        true => 1,
        false => -1,
    };
    libcc2rs::c_fclose((f).clone());
    printf!(b"%ld\n", { size_of_0(name.decay(),) });
    f = match CFile::open(
        &(Ptr::<i8>::from_string_literal(b"/dev/full")).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"w")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    printf!(
        b"%d ",
        match (Ptr::<i8>::from_string_literal(b"x"))
            .with_c_bytes(|__bytes| (f).write_stream(__bytes) == __bytes.len())
        {
            true => 1,
            false => -1,
        }
    );
    printf!(
        b"%d %d\n",
        libcc2rs::c_fflush((f).clone()),
        ((f).with(|__f| __f.err) as i32 != 0) as i32
    );
    libcc2rs::c_fclose((f).clone());
    f = match CFile::open(
        &(Ptr::<i8>::from_string_literal(b"/dev/full")).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"w")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    match (Ptr::<i8>::from_string_literal(b"x"))
        .with_c_bytes(|__bytes| (f).write_stream(__bytes) == __bytes.len())
    {
        true => 1,
        false => -1,
    };
    printf!(b"%d\n", libcc2rs::c_fclose((f).clone()));
    f = match CFile::open(
        &(name.decay()).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"r")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    printf!(
        b"%d %d\n",
        match (Ptr::<i8>::from_string_literal(b"x"))
            .with_c_bytes(|__bytes| (f).write_stream(__bytes) == __bytes.len())
        {
            true => 1,
            false => -1,
        },
        ((f).with(|__f| __f.err) as i32 != 0) as i32
    );
    libcc2rs::c_fclose((f).clone());
    printf!(b"twice\n");
    let mut child: i32 = libcc2rs::c_fork();
    if child == 0 {
        printf!(b"child\n");
        libcc2rs::cpp2rust_exit(0);
    }
    libcc2rs::c_waitpid(child, Ptr::<i32>::null(), 0);
    libcc2rs::c_fflush(libcc2rs::c_stdout());
    child = libcc2rs::c_fork();
    if child == 0 {
        printf!(b"lost\n");
        libcc2rs::cpp2rust_quick_exit(0);
    }
    libcc2rs::c_waitpid(child, Ptr::<i32>::null(), 0);
    libcc2rs::c_write(
        1,
        (Ptr::<i8>::from_string_literal(b"first\n")).to_any(),
        6_usize,
    );
    printf!(b"second\n");
    libcc2rs::c_write(
        1,
        (Ptr::<i8>::from_string_literal(b"before\n")).to_any(),
        7_usize,
    );
    libcc2rs::c_atexit(FnPtr::<fn()>::new(at_exit_1));
    f = match CFile::open(
        &(name.decay()).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"w")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    match (Ptr::<i8>::from_string_literal(b"not closed"))
        .with_c_bytes(|__bytes| (f).write_stream(__bytes) == __bytes.len())
    {
        true => 1,
        false => -1,
    };
    match (name.decay()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
