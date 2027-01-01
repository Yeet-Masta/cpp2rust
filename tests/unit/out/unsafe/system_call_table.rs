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
pub struct fg {
    pub jointype: u8,
    __bits0: [u8; 7],
    pub q: *mut i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct item {
    pub fg: fg,
    pub s: i16,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct sys {
    pub name: *const libc::c_char,
    pub cur: Option<unsafe fn()>,
}
pub static mut table_0: std::cell::LazyCell<[sys; 5]> = std::cell::LazyCell::new(|| unsafe {
    [
        sys {
            name: (c"fcntl".as_ptr().cast_mut()).cast_const(),
            cur: std::mem::transmute::<
                Option<unsafe fn(i32, i32, Box<[VaArg]>) -> i32>,
                Option<unsafe fn()>,
            >(Some(c_fcntl as unsafe fn(i32, i32, Box<[VaArg]>) -> i32)),
        },
        sys {
            name: (c"mremap".as_ptr().cast_mut()).cast_const(),
            cur: std::mem::transmute::<
                Option<
                    unsafe fn(
                        *mut ::libc::c_void,
                        usize,
                        usize,
                        i32,
                        Box<[VaArg]>,
                    ) -> *mut ::libc::c_void,
                >,
                Option<unsafe fn()>,
            >(Some(
                c_mremap
                    as unsafe fn(
                        *mut ::libc::c_void,
                        usize,
                        usize,
                        i32,
                        Box<[VaArg]>,
                    ) -> *mut ::libc::c_void,
            )),
        },
        sys {
            name: (c"ioctl".as_ptr().cast_mut()).cast_const(),
            cur: std::mem::transmute::<
                Option<unsafe fn(i32, u64, Box<[VaArg]>) -> i32>,
                Option<unsafe fn()>,
            >(Some(c_ioctl as unsafe fn(i32, u64, Box<[VaArg]>) -> i32)),
        },
        sys {
            name: (c"open".as_ptr().cast_mut()).cast_const(),
            cur: std::mem::transmute::<
                Option<unsafe fn(*const libc::c_char, i32, Box<[VaArg]>) -> i32>,
                Option<unsafe fn()>,
            >(Some(
                c_open as unsafe fn(*const libc::c_char, i32, Box<[VaArg]>) -> i32,
            )),
        },
        sys {
            name: (c"close".as_ptr().cast_mut()).cast_const(),
            cur: std::mem::transmute::<Option<unsafe fn(i32) -> i32>, Option<unsafe fn()>>(Some(
                close_pointer_5 as unsafe fn(i32) -> i32,
            )),
        },
    ]
});
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut it: [item; 3] = [<item>::default(); 3];
    {
        let mut __tmp_0 = { (it.as_mut_ptr() as *mut ::libc::c_void) };
        let byte_0 = (__tmp_0) as *mut u8;
        for offset in 0..(::std::mem::size_of::<[item; 3]>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_0)
    };
    it[(1) as usize].fg.jointype = 4_u8;
    it[(2) as usize].s = 1_i16;
    it[(2) as usize].fg.jointype =
        ((it[(2) as usize].fg.jointype as i32) | (it[(1) as usize].fg.jointype as i32)) as u8;
    {
        let __tmp_1 = (({
            it[(1) as usize].fg.jointype = ((it[(1) as usize].fg.jointype as i32) | 3) as u8;
            it[(1) as usize].fg.jointype
        }) as i32);
        it[(0) as usize].fg.jointype = ((it[(0) as usize].fg.jointype as i32) | __tmp_1) as u8
    };
    match (
        {
            ((match ({ 9_u32 }, &mut (it[(1) as usize].fg.__bits0)) {
                (__tmp_2, __tmp_3) => {
                    (*__tmp_3).set_bits::<u32>(3, 5, __tmp_2);
                    (*__tmp_3).bits::<u32>(3, 5)
                }
            }) as i32)
        },
        &mut (it[(0) as usize].fg.__bits0),
    ) {
        (__tmp_4, __tmp_5) => {
            (*__tmp_5).set_bits::<u32>(
                0,
                3,
                (((*__tmp_5).bits::<u32>(0, 3) as i32) | __tmp_4) as u32,
            );
        }
    };
    {
        let __tmp_6 = (({
            it[(1) as usize].s = ((it[(1) as usize].s as i32) - 70000) as i16;
            it[(1) as usize].s
        }) as i32);
        it[(2) as usize].s = ((it[(2) as usize].s as i32) + __tmp_6) as i16
    };
    libc::printf(
        (c"%d %d %d %d %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (it[(0) as usize].fg.jointype as i32),
        (it[(1) as usize].fg.jointype as i32),
        (it[(2) as usize].fg.jointype as i32),
        (it[(0) as usize].fg.__bits0.bits::<u32>(0, 3) as i32),
        (it[(1) as usize].fg.__bits0.bits::<u32>(3, 5) as i32),
        (it[(2) as usize].s as i32),
        (it[(1) as usize].s as i32),
    );
    let mut all: u8 = 0_u8;
    all = ((all as i32)
        | (({
            it[(0) as usize].fg.jointype = it[(1) as usize].fg.jointype;
            it[(0) as usize].fg.jointype
        }) as i32)) as u8;
    let mut k: i32 = 0;
    k += (({
        it[(0) as usize].s = it[(2) as usize].s;
        it[(0) as usize].s
    }) as i32);
    k |= ((match ({ 6_u32 }, &mut (it[(0) as usize].fg.__bits0)) {
        (__tmp_7, __tmp_8) => {
            (*__tmp_8).set_bits::<u32>(0, 3, __tmp_7);
            (*__tmp_8).bits::<u32>(0, 3)
        }
    }) as i32);
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (all as i32),
        (k),
        (it[(0) as usize].fg.__bits0.bits::<u32>(0, 3) as i32),
    );
    let mut fd: i32 =
        (std::mem::transmute::<
            Option<unsafe fn()>,
            Option<unsafe fn(*const libc::c_char, i32, Box<[VaArg]>) -> i32>,
        >(((*std::cell::LazyCell::force_mut(&mut *&raw mut table_0))[(3) as usize].cur)))
        .unwrap()(
            (c"/dev/null".as_ptr().cast_mut()).cast_const(),
            ::libc::O_RDWR,
            Box::new([]),
        );
    let mut fl: i32 =
        (std::mem::transmute::<
            Option<unsafe fn()>,
            Option<unsafe fn(i32, i32, Box<[VaArg]>) -> i32>,
        >(((*std::cell::LazyCell::force_mut(&mut *&raw mut table_0))[(0) as usize].cur)))
        .unwrap()(fd, 3, Box::new([]));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((fl) & (3)),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((std::mem::transmute::<
            Option<unsafe fn()>,
            Option<unsafe fn(i32, i32, Box<[VaArg]>) -> i32>,
        >(((*std::cell::LazyCell::force_mut(&mut *&raw mut table_0))[(0) as usize].cur)))
        .unwrap()(fd, 2, Box::new([(1).into()]))),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((std::mem::transmute::<
            Option<unsafe fn()>,
            Option<unsafe fn(i32, i32, Box<[VaArg]>) -> i32>,
        >(((*std::cell::LazyCell::force_mut(&mut *&raw mut table_0))[(0) as usize].cur)))
        .unwrap()(fd, 1, Box::new([]))),
    );
    let mut n: i32 = 0;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((std::mem::transmute::<
            Option<unsafe fn()>,
            Option<unsafe fn(i32, u64, Box<[VaArg]>) -> i32>,
        >(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut table_0))[(2) as usize].cur)
        ))
        .unwrap()(fd, 21531_u64, Box::new([(&mut n as *mut i32).into()])))
            < (0)) as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((std::mem::transmute::<Option<unsafe fn()>, Option<unsafe fn(i32) -> i32>>(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut table_0))[(4) as usize].cur),
        ))
        .unwrap()(fd)),
    );
    let mut m: *mut libc::c_char = (libc::mmap(
        std::ptr::null_mut() as *mut ::libc::c_void,
        4096_usize as usize,
        ((1) | (2)) as i32,
        ((2) | (32)) as i32,
        -1_i32 as i32,
        (0 as ::libc::off_t) as i64,
    ) as *mut libc::c_char);
    (*m.offset((5) as isize)) = (('q' as i32) as libc::c_char);
    m = ((std::mem::transmute::<
        Option<unsafe fn()>,
        Option<
            unsafe fn(*mut ::libc::c_void, usize, usize, i32, Box<[VaArg]>) -> *mut ::libc::c_void,
        >,
    >(((*std::cell::LazyCell::force_mut(&mut *&raw mut table_0))[(1) as usize].cur)))
    .unwrap()(
        (m as *mut ::libc::c_void),
        4096_usize,
        8192_usize,
        1,
        Box::new([]),
    ) as *mut libc::c_char);
    (*m.offset((8000) as isize)) = (1 as libc::c_char);
    libc::printf(
        (c"%c\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*m.offset((5) as isize)) as i32),
    );
    libc::munmap(
        (m as *mut ::libc::c_void) as *mut ::libc::c_void,
        8192_usize as usize,
    );
    return 0;
}
pub unsafe fn close_pointer_5(mut arg0: i32) -> i32 {
    return libc::close((arg0));
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const table_0);
}
