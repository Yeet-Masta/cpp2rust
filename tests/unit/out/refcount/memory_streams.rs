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
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"ab\0cd\0\0\0")));
    let o: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 16])));
    let mut f: Ptr<CFile> = libcc2rs::c_fmemopen(
        ((b.decay()).to_any()),
        (8_usize),
        (Ptr::<i8>::from_string_literal(b"r")),
    );
    printf!(
        b"%zu\n",
        libcc2rs::c_fread(((o.decay()).to_any()), (1_usize), (16_usize), ((f).clone()))
    );
    match (f).with_mut(|__f| __f.seek((0_i64), (::libc::SEEK_END))) {
        -1 => -1,
        _ => 0,
    };
    printf!(b"%ld\n", (f).with(|__f| __f.tell()));
    libcc2rs::c_fclose(((f).clone()));
    f = libcc2rs::c_fmemopen(
        ((b.decay()).to_any()),
        (8_usize),
        (Ptr::<i8>::from_string_literal(b"r+")),
    );
    printf!(
        b"%zu\n",
        libcc2rs::c_fread(((o.decay()).to_any()), (1_usize), (16_usize), ((f).clone()))
    );
    match (f).with_mut(|__f| __f.seek((0_i64), (::libc::SEEK_END))) {
        -1 => -1,
        _ => 0,
    };
    printf!(b"%ld\n", (f).with(|__f| __f.tell()));
    libcc2rs::c_fclose(((f).clone()));
    f = libcc2rs::c_fmemopen(
        ((b.decay()).to_any()),
        (8_usize),
        (Ptr::<i8>::from_string_literal(b"w")),
    );
    printf!(
        b"%d ",
        (((b.decay()).to_c_string_iterator().count()) as i32)
    );
    match (Ptr::<i8>::from_string_literal(b"xyzxyzxyzxyz"))
        .with_c_bytes(|__bytes| (f).with_mut(|__f| __f.write(__bytes)) == __bytes.len())
    {
        true => 0,
        false => -1,
    };
    printf!(b"%d\n", libcc2rs::c_fflush(((f).clone())));
    libcc2rs::c_fclose(((f).clone()));
    libcc2rs::c_fwrite(
        ((b.decay()).to_any()),
        (1_usize),
        (8_usize),
        (libcc2rs::c_stdout()),
    );
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().with_mut(|__f| __f.write(&__bytes)) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    f = libcc2rs::c_fmemopen(
        ((b.decay()).to_any()),
        (8_usize),
        (Ptr::<i8>::from_string_literal(b"a")),
    );
    printf!(b"%ld\n", (f).with(|__f| __f.tell()));
    libcc2rs::c_fclose(((f).clone()));
    {
        let mut __tmp_0 = { b.decay() };
        let mut __s = (Ptr::<i8>::from_string_literal(b"abc")).to_c_u8_bytes();
        __s.push(0);
        (__tmp_0).write_c_bytes(&__s);
        ((__tmp_0).clone())
    };
    f = libcc2rs::c_fmemopen(
        ((b.decay()).to_any()),
        (8_usize),
        (Ptr::<i8>::from_string_literal(b"a+")),
    );
    match (Ptr::<i8>::from_string_literal(b"de"))
        .with_c_bytes(|__bytes| (f).with_mut(|__f| __f.write(__bytes)) == __bytes.len())
    {
        true => 0,
        false => -1,
    };
    libcc2rs::c_fclose(((f).clone()));
    {
        let mut __bytes = (b.decay()).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().with_mut(|__f| __f.write(&__bytes)) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    f = libcc2rs::c_fmemopen(
        (AnyPtr::default()),
        (8_usize),
        (Ptr::<i8>::from_string_literal(b"w+")),
    );
    match (Ptr::<i8>::from_string_literal(b"hello"))
        .with_c_bytes(|__bytes| (f).with_mut(|__f| __f.write(__bytes)) == __bytes.len())
    {
        true => 0,
        false => -1,
    };
    (f).with_mut(|__f| __f.rewind());
    printf!(b"%s\n", {
        let mut __tmp_1 = { o.decay() };
        if (16) <= 0 {
            Ptr::null()
        } else {
            let __max = ((16) - 1) as usize;
            let mut __dst = (__tmp_1).clone();
            let mut __count: usize = 0;
            let __failed = (f).with_mut(|__f| {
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
                ((__tmp_1).clone())
            }
        }
    });
    libcc2rs::c_fclose(((f).clone()));
    let p: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let n: Value<usize> = Rc::new(RefCell::new(0_usize));
    f = libcc2rs::c_open_memstream((p.as_pointer()), (n.as_pointer()));
    fprintf!(
        (f).clone(),
        b"%d-%s",
        5,
        Ptr::<i8>::from_string_literal(b"xx")
    );
    libcc2rs::c_fflush(((f).clone()));
    printf!(b"%s %zu\n", (*p.borrow()).clone(), (*n.borrow()));
    match (Ptr::<i8>::from_string_literal(b"more"))
        .with_c_bytes(|__bytes| (f).with_mut(|__f| __f.write(__bytes)) == __bytes.len())
    {
        true => 0,
        false => -1,
    };
    match (f).with_mut(|__f| __f.seek((1_i64), (::libc::SEEK_SET))) {
        -1 => -1,
        _ => 0,
    };
    libcc2rs::c_fflush(((f).clone()));
    printf!(b"%s %zu\n", (*p.borrow()).clone(), (*n.borrow()));
    libcc2rs::c_fclose(((f).clone()));
    printf!(b"%s %zu\n", (*p.borrow()).clone(), (*n.borrow()));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
