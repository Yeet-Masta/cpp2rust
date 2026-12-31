#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut t_0: std::cell::LazyCell<
    [Option<unsafe fn(*const libc::c_char, *const libc::c_char) -> i32>; 1],
> = std::cell::LazyCell::new(|| unsafe {
    [Some(
        strcmp_pointer_1 as unsafe fn(*const libc::c_char, *const libc::c_char) -> i32,
    )]
});
pub static mut u_2: std::cell::LazyCell<[Option<unsafe fn(i32) -> i32>; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            Some(toupper_pointer_3 as unsafe fn(i32) -> i32),
            Some(tolower_pointer_4 as unsafe fn(i32) -> i32),
        ]
    });
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct ops {
    pub al: Option<unsafe fn(usize) -> *mut ::libc::c_void>,
    pub fr: Option<unsafe fn(*mut ::libc::c_void)>,
    pub m: Option<unsafe fn(f64) -> f64>,
    pub len: Option<unsafe fn(*const libc::c_char) -> usize>,
}
pub static mut o_5: std::cell::LazyCell<ops> = std::cell::LazyCell::new(|| unsafe {
    ops {
        al: Some(c_malloc as unsafe fn(usize) -> *mut ::libc::c_void),
        fr: Some(c_free as unsafe fn(*mut ::libc::c_void)),
        m: Some(sqrt_pointer_8 as unsafe fn(f64) -> f64),
        len: Some(strlen_pointer_9 as unsafe fn(*const libc::c_char) -> usize),
    }
});
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut p: *mut libc::c_char = (((*std::cell::LazyCell::force_mut(&mut *&raw mut o_5)).al)
        .unwrap()(4_usize) as *mut libc::c_char);
    libc::strcpy((p), ((c"abc".as_ptr().cast_mut()).cast_const()));
    libc::printf(
        (c"%d %c%c %g %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut t_0))[(0) as usize]).unwrap()(
            (c"a".as_ptr().cast_mut()).cast_const(),
            (c"a".as_ptr().cast_mut()).cast_const(),
        )),
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut u_2))[(0) as usize]).unwrap()(
            ('x' as i32),
        )),
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut u_2))[(1) as usize]).unwrap()(
            ('Y' as i32),
        )),
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut o_5)).m).unwrap()(9_f64)),
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut o_5)).len).unwrap()((p).cast_const())),
    );
    ((*std::cell::LazyCell::force_mut(&mut *&raw mut o_5)).fr).unwrap()((p as *mut ::libc::c_void));
    let mut c: Option<unsafe fn(*const libc::c_char, *const libc::c_char) -> i32> =
        Some(strcmp_pointer_1 as unsafe fn(*const libc::c_char, *const libc::c_char) -> i32);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((c).unwrap()(
            (c"b".as_ptr().cast_mut()).cast_const(),
            (c"a".as_ptr().cast_mut()).cast_const(),
        )) > (0)) as i32),
    );
    return 0;
}
pub unsafe fn strcmp_pointer_1(
    mut arg0: *const libc::c_char,
    mut arg1: *const libc::c_char,
) -> i32 {
    return libc::strcmp((arg0), (arg1));
}
pub unsafe fn toupper_pointer_3(mut arg0: i32) -> i32 {
    return if (0..=255).contains(&(arg0)) {
        ((arg0) as u8).to_ascii_uppercase() as i32
    } else {
        (arg0)
    };
}
pub unsafe fn tolower_pointer_4(mut arg0: i32) -> i32 {
    return libcc2rs::ctype::tolower((arg0));
}
pub unsafe fn sqrt_pointer_8(mut arg0: f64) -> f64 {
    return (arg0).sqrt();
}
pub unsafe fn strlen_pointer_9(mut arg0: *const libc::c_char) -> usize {
    return libc::strlen((arg0));
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const t_0);
    std::cell::LazyCell::force(&*&raw const u_2);
    std::cell::LazyCell::force(&*&raw const o_5);
}
