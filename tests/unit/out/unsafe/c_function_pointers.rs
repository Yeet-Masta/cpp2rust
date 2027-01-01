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
pub struct Flex {
    pub n: i32,
    pub tag: libc::c_char,
    pub items: [i16; 0],
}
pub static mut flex_0: std::cell::LazyCell<libcc2rs::WithFlexibleArray<Flex, 12>> =
    std::cell::LazyCell::new(|| unsafe {
        let mut __storage = libcc2rs::WithFlexibleArray::new(Flex {
            n: 3,
            tag: (('t' as i32) as libc::c_char),
            items: [],
        });
        __storage.write::<[i16; 3]>(6, [10_i16, 20_i16, 30_i16]);
        __storage
    });
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_1 {
    pub c: libc::c_char,
    pub text: [libc::c_char; 0],
}
pub static mut name_2: std::cell::LazyCell<libcc2rs::WithFlexibleArray<anon_1, 7>> =
    std::cell::LazyCell::new(|| unsafe {
        let mut __storage = libcc2rs::WithFlexibleArray::new(anon_1 {
            c: (('x' as i32) as libc::c_char),
            text: [],
        });
        __storage.write::<[libc::c_char; 6]>(1, std::mem::transmute(*b"hello\0"));
        __storage
    });
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Args {
    pub n: i32,
    pub ap: *const VaArg,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Off {
    pub a: i32,
    pub b: [libc::c_char; 6],
    pub c: f64,
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pk {
    pub c: libc::c_char,
    pub f: f32,
}
pub unsafe fn apply_3(mut f: Option<unsafe fn() -> i32>, mut x: i32) -> i32 {
    return (std::mem::transmute::<Option<unsafe fn() -> i32>, Option<unsafe fn(i32) -> i32>>(f))
        .unwrap()(x);
}
pub unsafe fn twice_4(mut x: i32) -> i32 {
    return (2) * (x);
}
pub unsafe fn seven_5() -> i32 {
    return 7;
}
pub unsafe fn handler_6() {
    libc::puts((c"signal".as_ptr().cast_mut()).cast_const());
}
pub unsafe fn half_7(mut x: f32) -> f32 {
    return (x) / (2_f32);
}
pub unsafe fn length_8(mut s: *mut u8) -> i32 {
    let mut n: i32 = 0;
    'loop_: while (*s.postfix_inc()) != 0 {
        n.postfix_inc();
    }
    return n;
}
pub unsafe fn bump_9(mut p: *mut u32) {
    (*p).prefix_inc();
}
pub unsafe fn next_10(mut args: *mut Args) -> i32 {
    return (*args).ap.arg::<i32>();
}
pub unsafe fn total_11(mut n: i32, __args: Box<[VaArg]>) -> i32 {
    let mut args: Args = <Args>::default();
    args.n = n;
    args.ap = __args.as_ptr();
    let mut sum: i32 = 0;
    'loop_: while args.n.postfix_dec() != 0 {
        sum = ((sum) * (10)) + (next_10(&mut args as *mut Args));
    }
    return sum;
}
pub unsafe fn wide_12(mut n: i32, __args: Box<[VaArg]>) -> i128 {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    let mut r: i128 = (ap.arg::<i128>()) + (ap.arg::<i32>() as i128);
    return r;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        (c"%d %c %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*&mut *(*std::cell::LazyCell::force_mut(&mut *&raw mut flex_0)).value).n,
        (*&mut *(*std::cell::LazyCell::force_mut(&mut *&raw mut flex_0)).value).tag as i32,
        (*(*&mut *(*std::cell::LazyCell::force_mut(&mut *&raw mut flex_0)).value)
            .items
            .as_mut_ptr()
            .add((0) as usize)) as i32,
        (*(*&mut *(*std::cell::LazyCell::force_mut(&mut *&raw mut flex_0)).value)
            .items
            .as_mut_ptr()
            .add((1) as usize)) as i32,
        (*(*&mut *(*std::cell::LazyCell::force_mut(&mut *&raw mut flex_0)).value)
            .items
            .as_mut_ptr()
            .add((2) as usize)) as i32,
    );
    (*(*&mut *(*std::cell::LazyCell::force_mut(&mut *&raw mut flex_0)).value)
        .items
        .as_mut_ptr()
        .add((1) as usize)) = (((*(*&mut *(*std::cell::LazyCell::force_mut(&mut *&raw mut flex_0))
        .value)
        .items
        .as_mut_ptr()
        .add((1) as usize)) as i32)
        + 5) as i16;
    libc::printf(
        (c"%d %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*(*&mut *(*std::cell::LazyCell::force_mut(&mut *&raw mut flex_0)).value)
            .items
            .as_mut_ptr()
            .add((1) as usize)) as i32,
        (*&mut *(*std::cell::LazyCell::force_mut(&mut *&raw mut name_2)).value)
            .text
            .as_mut_ptr(),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        apply_3(
            std::mem::transmute::<Option<unsafe fn(i32) -> i32>, Option<unsafe fn() -> i32>>(Some(
                twice_4 as unsafe fn(i32) -> i32,
            )),
            21,
        ),
        apply_3(Some(seven_5 as unsafe fn() -> i32), 1),
    );
    libcc2rs::set_signal_handler_unsafe(
        10,
        (std::mem::transmute::<Option<unsafe fn()>, Option<unsafe fn(i32)>>(Some(
            handler_6 as unsafe fn(),
        ))),
    );
    libcc2rs::raise_signal_unsafe(10);
    libc::printf(
        (c"%g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        half_7(5_f64 as f32) as f64,
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        length_8(c"four".as_ptr().cast_mut() as *mut u8),
    );
    let mut i: i32 = -1_i32;
    bump_9((&mut i as *mut i32) as *mut u32);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        i,
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        total_11(3, Box::new([(1).into(), (2).into(), (3).into()])),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((wide_12(2, Box::new([((1 as i128) << (100)).into(), (5).into()]))) >> (99)) as i32,
    );
    libc::printf(
        (c"%zu %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (&mut (*::std::hint::black_box(0 as *mut Off)).b as *mut [libc::c_char; 6]) as usize,
        (&mut (*::std::hint::black_box(0 as *mut Off)).c as *mut f64) as usize,
    );
    let mut pk: Pk = Pk {
        c: (('a' as i32) as libc::c_char),
        f: 1.5_f32,
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((pk.f) == (1.5_f32)) && ((pk.f) != (2_f32))) as i32,
    );
    if (i) == (77) {
        libc::printf(
            (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (i) / (::std::hint::black_box(0)),
            (i) << (::std::hint::black_box(40)),
        );
    }
    if i != 0 {
        &(libc::puts((c"yes".as_ptr().cast_mut()).cast_const()));
    } else {
    };
    if (i) == (0) {
        i = 5;
    } else {
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        i,
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const flex_0);
    std::cell::LazyCell::force(&*&raw const name_2);
}
