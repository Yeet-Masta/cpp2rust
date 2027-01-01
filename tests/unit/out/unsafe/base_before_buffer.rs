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
pub struct Window {
    pub base: *const u8,
    pub next: *const u8,
    pub limit: u32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Workspace {
    pub start: *mut libc::c_char,
    pub used: *mut libc::c_char,
}
pub unsafe fn reserve_0(mut ws: *mut Workspace, mut n: usize) -> *mut ::libc::c_void {
    let mut p: *mut ::libc::c_void = ((*ws).used as *mut ::libc::c_void);
    (*ws).used = ((*ws).used).wrapping_add(n as usize);
    return p;
}
pub unsafe fn update_1(mut w: *mut Window, mut src: *const u8, mut n: usize) {
    let mut distance: usize = (((((*w).next as usize)
        .wrapping_sub((*w).base as usize)
        .cast_signed()
        / ::std::mem::size_of::<u8>().cast_signed()) as i64)
        as usize);
    (*w).limit = (distance as u32);
    (*w).base = src.offset(-((distance) as isize));
    (*w).next = src.offset((n) as isize);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut ws: Workspace = <Workspace>::default();
    ws.start = {
        ws.used = (c_malloc((1024_usize)) as *mut libc::c_char);
        ws.used
    };
    let mut w: *mut Window =
        (reserve_0((&mut ws as *mut Workspace), ::std::mem::size_of::<Window>()) as *mut Window);
    (*w).base = (c" ".as_ptr().cast_mut() as *const u8);
    (*w).next = (*w).base.offset((2) as isize);
    let mut a: *mut u8 = (c_malloc((100_usize)) as *mut u8);
    let mut b: *mut u8 = (c_malloc((50_usize)) as *mut u8);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (100)) {
            'for_body: {
                (*a.offset((i) as isize)) = (i as u8);
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (50)) {
            'for_body: {
                (*b.offset((i) as isize)) = (((200) + (i)) as u8);
            }
            i.postfix_inc();
        }
    }
    update_1(w, (a).cast_const(), 100_usize);
    let mut ip: *const u8 = (*w).base.offset(((*w).limit) as isize);
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((ip) == (a as *const u8)) as i32),
        ((*ip) as i32),
        ((*(*w)
            .base
            .offset((((*w).limit).wrapping_add(99_u32)) as isize)) as i32),
    );
    update_1(w, (b).cast_const(), 50_usize);
    libc::printf(
        (c"%u %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*w).limit),
        ((*(*w).base.offset(((*w).limit) as isize)) as i32),
        ((((*w).base.offset(((*w).limit) as isize)) == (b as *const u8)) as i32),
        ((((*w).next) == (b.offset((50) as isize) as *const u8)) as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((b.offset((50) as isize) as usize)
            .wrapping_sub((*w).base as usize)
            .cast_signed()
            / ::std::mem::size_of::<u8>().cast_signed()) as i64) as i32),
    );
    c_free((a as *mut ::libc::c_void));
    c_free((b as *mut ::libc::c_void));
    c_free((ws.start as *mut ::libc::c_void));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
