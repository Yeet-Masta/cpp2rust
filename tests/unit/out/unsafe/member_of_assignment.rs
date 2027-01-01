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
pub struct anon_0 {
    pub v: i32,
    pub d: i16,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union Slot_union {
    pub val: i32,
    pub s: anon_0,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union SlotRef_union {
    pub p: *mut Slot_union,
    pub offset: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct state {
    pub top: SlotRef_union,
    pub stack: [Slot_union; 8],
}
pub unsafe fn put_1(mut L: *mut state, mut v: i32) {
    (*(&mut (*((*L).top.p)).val as *mut i32).offset((0) as isize)) = v;
    (*L).top.p.postfix_inc();
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut st: state = <state>::default();
    let mut L: *mut state = (&mut st as *mut state);
    (*L).top.p = (*L).stack.as_mut_ptr();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (5)) {
            'for_body: {
                put_1(L, ((i) * (i)));
            }
            i.prefix_inc();
        }
    }
    let mut a: *mut i32 = (&mut (*(*(*L).top.p.prefix_dec())).val as *mut i32);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*a),
    );
    let mut b: *mut i32 = (&mut (*((*L).top.p.postfix_dec())).val as *mut i32);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*b),
    );
    let mut c: *mut i32 = (&mut (*(*(match ({ 1 }, (&mut (*L).top.p as *mut *mut Slot_union)) {
        (__tmp_1, __tmp_0) => {
            __tmp_0.write((*__tmp_0).offset(-(__tmp_1 as isize)));
            __tmp_0
        }
    })))
    .val as *mut i32);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*c),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*(*(*L).top.p.prefix_dec())).val),
    );
    let mut s: u32 = 5_u32;
    let mut buf: [libc::c_char; 4] = [(0 as libc::c_char); 4];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                buf[(i) as usize] = (*c"abcdef"
                    .as_ptr()
                    .cast_mut()
                    .offset((((s).wrapping_add((i as u32))).wrapping_rem(6_u32)) as isize));
            }
            i.prefix_inc();
        }
    }
    buf[(3) as usize] = (0 as libc::c_char);
    let mut d: libc::c_char = (*c"xyz".as_ptr().cast_mut().offset((2) as isize));
    let mut t: *const libc::c_char = (&mut (*c"hello".as_ptr().cast_mut().offset((2) as isize))
        as *mut libc::c_char)
        .cast_const();
    libc::printf(
        (c"%s %c %s %c\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (buf.as_mut_ptr()),
        (d as i32),
        (t),
        ((*c"q".as_ptr().cast_mut()) as i32),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
