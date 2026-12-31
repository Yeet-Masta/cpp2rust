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
pub struct item {
    pub a: i32,
    pub b: f64,
}
pub unsafe fn fill_0(mut base: *mut ::libc::c_void, mut n: usize, mut size: usize, mut v: i32) {
    {
        let mut p: *mut ::libc::c_void = base;
        'loop_: while ((p) < (base.offset(((n).wrapping_mul(size)) as isize))) {
            'for_body: {
                {
                    let mut __tmp_0 = { v.postfix_inc() };
                    let byte_0 = (p) as *mut u8;
                    for offset in 0..(size) {
                        *byte_0.offset(offset as isize) = (__tmp_0) as u8;
                    }
                    (p)
                };
            }
            p = (p).wrapping_add(size as usize);
        }
    }
}
pub unsafe fn id_1(mut p: *mut ::libc::c_void) -> i32 {
    return (*((p.offset((4) as isize)) as *mut i32));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct view {
    pub at: *const ::libc::c_void,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: [i32; 4] = [1, 2, 3, 4];
    let mut p: *mut ::libc::c_void = (a.as_mut_ptr() as *mut ::libc::c_void);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (id_1(p)),
    );
    p = p.offset((::std::mem::size_of::<i32>()) as isize);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*(p as *mut i32)),
    );
    p.postfix_inc();
    p = (p).wrapping_add((3 as i32) as usize);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*(p as *mut i32)),
    );
    p = (p).wrapping_sub((4 as i32) as usize);
    p.prefix_inc();
    p.prefix_dec();
    p.postfix_dec();
    p.prefix_inc();
    let mut end: *const ::libc::c_void =
        ((a.as_mut_ptr().offset((4) as isize) as *mut i32) as *const ::libc::c_void);
    libc::printf(
        (c"%td %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((end as usize).wrapping_sub(p as usize).cast_signed()) as i64),
        (((end) > (p as *const ::libc::c_void)) as i32),
    );
    let mut s: *mut item = (c_malloc((::std::mem::size_of::<item>())) as *mut item);
    (*s).b = 2.5_f64;
    let mut f: *mut ::libc::c_void = (s as *mut ::libc::c_void);
    libc::printf(
        (c"%g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*((f.offset((::std::mem::offset_of!(item, b)) as isize)) as *mut f64)),
    );
    let mut back: *mut item = (((&mut (*s).b as *mut f64) as *mut ::libc::c_void)
        .offset(-((::std::mem::offset_of!(item, b)) as isize))
        as *mut item);
    (*back).a = 7;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*s).a),
    );
    let mut bytes: [u8; 6] = [0_u8; 6];
    fill_0(
        (bytes.as_mut_ptr() as *mut ::libc::c_void),
        3_usize,
        2_usize,
        5,
    );
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (bytes[(0) as usize] as i32),
        (bytes[(3) as usize] as i32),
        (bytes[(5) as usize] as i32),
    );
    let mut v: view = view {
        at: (a.as_mut_ptr() as *const ::libc::c_void),
    };
    v.at = (v.at).wrapping_add((8 as i32) as usize);
    libc::printf(
        (c"%d %zu %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*(v.at as *const i32)),
        (1_usize),
        (1_usize),
    );
    let mut q: *const ::libc::c_void = v.at.offset(-((4) as isize));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*(q as *const i32)),
    );
    c_free((s as *mut ::libc::c_void));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
