#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
pub unsafe fn out_0(mut fmt: *const libc::c_char, __args: Box<[VaArg]>) {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    libcc2rs::unsafe_va::vprintf((fmt), (ap));
}
pub unsafe fn bounded_1(
    mut buf: *mut libc::c_char,
    mut n: usize,
    mut f: *const libc::c_char,
    __args: Box<[VaArg]>,
) -> i32 {
    let mut ap: *const VaArg = ::std::ptr::null();
    let mut copy: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    copy = ap.clone();
    let mut need: i32 =
        libcc2rs::unsafe_va::vsnprintf((std::ptr::null_mut()), (0_usize), (f), (copy));
    let mut same: i32 = libcc2rs::unsafe_va::vsnprintf((buf), (n), (f), (ap));
    return if ((need) == (same)) { need } else { -1_i32 };
}
pub unsafe fn vlog_2(
    mut to: *mut ::libc::FILE,
    mut level: *const libc::c_char,
    mut f: *const libc::c_char,
    mut ap: *const VaArg,
) {
    libc::fprintf(
        to as *mut ::libc::FILE,
        (c"[%s] ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (level),
    );
    libcc2rs::unsafe_va::vfprintf((to), (f), (ap));
    libc::fputc(('\n' as i32), (to));
}
pub unsafe fn info_3(mut f: *const libc::c_char, __args: Box<[VaArg]>) {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    vlog_2(
        c_stdout(),
        (c"info".as_ptr().cast_mut()).cast_const(),
        f,
        ap,
    );
}
pub unsafe fn allocated_4(mut f: *const libc::c_char, __args: Box<[VaArg]>) -> *mut libc::c_char {
    let mut text: *mut libc::c_char = std::ptr::null_mut();
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    let mut len: i32 =
        libcc2rs::unsafe_va::vasprintf((&mut text as *mut *mut libc::c_char), (f), (ap));
    return if ((len) < (0)) {
        std::ptr::null_mut()
    } else {
        text
    };
}
pub unsafe fn unbounded_5(
    mut buf: *mut libc::c_char,
    mut f: *const libc::c_char,
    __args: Box<[VaArg]>,
) -> i32 {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    let mut len: i32 = libcc2rs::unsafe_va::vsprintf((buf), (f), (ap));
    return len;
}
pub unsafe fn to_fd_6(mut fd: i32, mut f: *const libc::c_char, __args: Box<[VaArg]>) {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    libcc2rs::unsafe_va::vdprintf((fd), (f), (ap));
}
pub unsafe fn scan_7(
    mut s: *const libc::c_char,
    mut f: *const libc::c_char,
    __args: Box<[VaArg]>,
) -> i32 {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    let mut n: i32 = libcc2rs::unsafe_va::vsscanf((s), (f), (ap));
    return n;
}
pub unsafe fn scan_file_8(
    mut file: *mut ::libc::FILE,
    mut f: *const libc::c_char,
    __args: Box<[VaArg]>,
) -> i32 {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    let mut n: i32 = libcc2rs::unsafe_va::vfscanf((file), (f), (ap));
    return n;
}
pub unsafe fn prefixed_9(mut n: i32, __args: Box<[VaArg]>) {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    let mut sum: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                sum += ap.arg::<i32>();
            }
            i.prefix_inc();
        }
    }
    let mut f: *const libc::c_char = ap.arg::<*const libc::c_char>();
    libc::printf(
        (c"%d: ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sum),
    );
    libcc2rs::unsafe_va::vprintf((f), (ap));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    out_0(
        (c"%d %s %.2f %c%%\n".as_ptr().cast_mut()).cast_const(),
        Box::new([
            (1).into(),
            (c"two".as_ptr().cast_mut()).into(),
            (3_f64).into(),
            ('4' as i32).into(),
        ]),
    );
    out_0(
        (c"%5d|%-5d|%05d|%+d|%x|%#o\n".as_ptr().cast_mut()).cast_const(),
        Box::new([
            (1).into(),
            (2).into(),
            (3).into(),
            (4).into(),
            (255_u32).into(),
            (8_u32).into(),
        ]),
    );
    out_0(
        (c"%ld %llu %hhd %zu\n".as_ptr().cast_mut()).cast_const(),
        Box::new([
            (-5_i64).into(),
            (18446744073709551615_u64).into(),
            (300).into(),
            (::std::mem::size_of::<i32>()).into(),
        ]),
    );
    out_0(
        (c"%.3s|%*d|%-*s|\n".as_ptr().cast_mut()).cast_const(),
        Box::new([
            (c"abcdef".as_ptr().cast_mut()).into(),
            (6).into(),
            (42).into(),
            (4).into(),
            (c"x".as_ptr().cast_mut()).into(),
        ]),
    );
    out_0(
        (c"%ls %s\n".as_ptr().cast_mut()).cast_const(),
        Box::new([
            ([119 as i32, 105 as i32, 100 as i32, 101 as i32, 0 as i32]
                .as_ptr()
                .cast_mut())
            .into(),
            (c"bytes".as_ptr().cast_mut() as *mut u8).into(),
        ]),
    );
    out_0(
        (c"nothing\n".as_ptr().cast_mut()).cast_const(),
        Box::new([]),
    );
    let mut buf: [libc::c_char; 8] = [(0 as libc::c_char); 8];
    let mut len: i32 = ({
        let _buf: *mut libc::c_char = buf.as_mut_ptr();
        let _n: usize = ::std::mem::size_of::<[libc::c_char; 8]>();
        bounded_1(
            _buf,
            _n,
            (c"%s-%05ld".as_ptr().cast_mut()).cast_const(),
            Box::new([(c"abc".as_ptr().cast_mut()).into(), (42_i64).into()]),
        )
    });
    libc::printf(
        (c"%d %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (len),
        (buf.as_mut_ptr()),
    );
    info_3(
        (c"%s has %d items".as_ptr().cast_mut()).cast_const(),
        Box::new([(c"list".as_ptr().cast_mut()).into(), (3).into()]),
    );
    let mut text: *mut libc::c_char = allocated_4(
        (c"%d+%d=%d".as_ptr().cast_mut()).cast_const(),
        Box::new([(1).into(), (2).into(), (3).into()]),
    );
    libc::puts(((text).cast_const()));
    c_free((text as *mut ::libc::c_void));
    if ((libcc2rs::c_api::asprintf(
        (&mut text as *mut *mut libc::c_char) as *mut *mut libc::c_char,
        (c"<%s>".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"hello".as_ptr().cast_mut()),
    )) > (0))
    {
        libc::puts(((text).cast_const()));
        c_free((text as *mut ::libc::c_void));
    }
    let mut big: [libc::c_char; 32] = [(0 as libc::c_char); 32];
    len = unbounded_5(
        big.as_mut_ptr(),
        (c"%g %s".as_ptr().cast_mut()).cast_const(),
        Box::new([(0.5_f64).into(), (c"end".as_ptr().cast_mut()).into()]),
    );
    libc::printf(
        (c"%d %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (len),
        (big.as_mut_ptr()),
    );
    let mut seen: i32 = 0;
    out_0(
        (c"abc%n def\n".as_ptr().cast_mut()).cast_const(),
        Box::new([(&mut seen as *mut i32).into()]),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (seen),
    );
    libc::fflush((c_stdout()));
    to_fd_6(
        1,
        (c"%s\n".as_ptr().cast_mut()).cast_const(),
        Box::new([(c"direct".as_ptr().cast_mut()).into()]),
    );
    let mut x: i32 = 0_i32;
    let mut d: f64 = 0_f64;
    let mut w: [libc::c_char; 8] = [(0 as libc::c_char); 8];
    len = scan_7(
        (c"12 word 2.5".as_ptr().cast_mut()).cast_const(),
        (c"%d %7s %lf".as_ptr().cast_mut()).cast_const(),
        Box::new([
            (&mut x as *mut i32).into(),
            (w.as_mut_ptr()).into(),
            (&mut d as *mut f64).into(),
        ]),
    );
    libc::printf(
        (c"%d %d %s %.1f\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (len),
        (x),
        (w.as_mut_ptr()),
        (d),
    );
    let mut f: *mut ::libc::FILE = libc::tmpfile();
    libc::fputs(((c"7,8".as_ptr().cast_mut()).cast_const()), (f));
    libc::rewind((f));
    let mut y: i32 = 0_i32;
    len = scan_file_8(
        f,
        (c"%d,%d".as_ptr().cast_mut()).cast_const(),
        Box::new([(&mut x as *mut i32).into(), (&mut y as *mut i32).into()]),
    );
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (len),
        (x),
        (y),
    );
    libc::fclose((f));
    prefixed_9(
        2,
        Box::new([
            (10).into(),
            (20).into(),
            (c"%s %d\n".as_ptr().cast_mut()).into(),
            (c"after".as_ptr().cast_mut()).into(),
            (30).into(),
        ]),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
