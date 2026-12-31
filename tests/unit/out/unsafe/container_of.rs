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
pub struct list {
    pub next: *mut list,
    pub prev: *mut list,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct pt {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct job {
    pub name: [libc::c_char; 8],
    pub all: list,
    pub prio: i32,
    pub ready: list,
    pub at: pt,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct owner {
    pub tag: i32,
    pub main: job,
    pub more: [job; 2],
}
pub unsafe fn add_0(mut n: *mut list, mut h: *mut list) {
    (*n).next = h;
    (*n).prev = (*h).prev;
    (*(*h).prev).next = n;
    (*h).prev = n;
}
pub unsafe fn del_1(mut n: *mut list) {
    (*(*n).prev).next = (*n).next;
    (*(*n).next).prev = (*n).prev;
    (*n).next = {
        (*n).prev = n;
        (*n).prev
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut all: list = <list>::default();
    let mut ready: list = <list>::default();
    all.next = {
        all.prev = (&mut all as *mut list);
        all.prev
    };
    ready.next = {
        ready.prev = (&mut ready as *mut list);
        ready.prev
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                let mut j: *mut job = (c_malloc((::std::mem::size_of::<job>())) as *mut job);
                libc::sprintf(
                    (*j).name.as_mut_ptr() as *mut libc::c_char,
                    (c"j%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (i),
                );
                (*j).prio = ((i) * (i));
                (*j).at.x = i;
                (*j).at.y = -i;
                add_0((&mut (*j).all as *mut list), (&mut all as *mut list));
                if (((i) % (2)) != 0) {
                    add_0((&mut (*j).ready as *mut list), (&mut ready as *mut list));
                }
            }
            i.postfix_inc();
        }
    }
    let mut o: owner = <owner>::default();
    {
        let mut __tmp_0 = { ((&mut o as *mut owner) as *mut ::libc::c_void) };
        let byte_0 = (__tmp_0) as *mut u8;
        for offset in 0..(::std::mem::size_of::<owner>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_0)
    };
    libc::strcpy(
        (o.main.name.as_mut_ptr()),
        ((c"main".as_ptr().cast_mut()).cast_const()),
    );
    libc::strcpy(
        (o.more[(1) as usize].name.as_mut_ptr()),
        ((c"m1".as_ptr().cast_mut()).cast_const()),
    );
    o.main.prio = 50;
    o.more[(1) as usize].prio = 60;
    add_0((&mut o.main.ready as *mut list), (&mut ready as *mut list));
    add_0(
        (&mut o.more[(1) as usize].ready as *mut list),
        (&mut ready as *mut list),
    );
    let mut arr: [job; 3] = [
        job {
            name: std::mem::transmute(*b"a0\0\0\0\0\0\0"),
            all: <list>::default(),
            prio: 0_i32,
            ready: <list>::default(),
            at: <pt>::default(),
        },
        job {
            name: std::mem::transmute(*b"a1\0\0\0\0\0\0"),
            all: <list>::default(),
            prio: 9,
            ready: <list>::default(),
            at: <pt>::default(),
        },
        <job>::default(),
    ];
    add_0(
        (&mut arr[(1) as usize].ready as *mut list),
        (&mut ready as *mut list),
    );
    {
        let mut p: *mut list = ready.next;
        'loop_: while ((p) != (&mut ready as *mut list)) {
            'for_body: {
                let mut j: *mut job = ((((p) as *mut libc::c_char)
                    .offset(-((::std::mem::offset_of!(job, ready)) as isize)))
                    as *mut job);
                (*j).prio.postfix_inc();
                libc::printf(
                    (c"%s=%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    ((*j).name.as_mut_ptr()),
                    ((*j).prio),
                );
            }
            p = (*p).next;
        }
    }
    libc::printf(
        (c"\n%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (o.main.prio),
        (o.more[(1) as usize].prio),
        (arr[(1) as usize].prio),
    );
    let mut y: *mut i32 = (&mut arr[(2) as usize].at.y as *mut i32);
    (*((((y) as *mut libc::c_char).offset(-((::std::mem::offset_of!(pt, y)) as isize)))
        as *mut pt))
        .x = 12;
    let mut pp: *mut pt = (&mut arr[(2) as usize].at as *mut pt);
    (*((((pp) as *mut libc::c_char).offset(-((::std::mem::offset_of!(job, at)) as isize)))
        as *mut job))
        .prio = 13;
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (arr[(2) as usize].at.x),
        (arr[(2) as usize].prio),
    );
    let mut p: *mut list = all.next;
    'loop_: while ((p) != (&mut all as *mut list)) {
        let mut n: *mut list = (*p).next;
        let mut j: *mut job = ((((p) as *mut libc::c_char)
            .offset(-((::std::mem::offset_of!(job, all)) as isize)))
            as *mut job);
        del_1(p);
        libc::printf(
            (c"%s %d,%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            ((*j).name.as_mut_ptr()),
            ((*j).at.x),
            ((*j).at.y),
        );
        c_free((j as *mut ::libc::c_void));
        p = n;
    }
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((all.next) == (&mut all as *mut list)) as i32),
    );
    let mut ow: *mut owner = ((((&mut o.main as *mut job) as *mut libc::c_char)
        .offset(-((::std::mem::offset_of!(owner, main)) as isize)))
        as *mut owner);
    (*ow).tag = 4;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (o.tag),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
