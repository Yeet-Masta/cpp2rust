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
pub struct inner {
    pub a: i16,
    pub tag: [libc::c_char; 3],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct state {
    pub id: i32,
    __bits0: [u8; 4],
    pub codes: [[u8; 258]; 6],
    pub cube: [[[u16; 4]; 3]; 2],
    pub grid: [[inner; 2]; 2],
    pub one: inner,
    pub next: *mut state,
    pub fn_: Option<unsafe fn(*mut state, i32) -> i32>,
    pub big: [f64; 500],
}
pub unsafe fn zalloc_0(
    mut opaque: *mut ::libc::c_void,
    mut n: usize,
    mut size: usize,
) -> *mut ::libc::c_void {
    return c_calloc((n), (size));
}
pub unsafe fn add_1(mut s: *mut state, mut x: i32) -> i32 {
    return (((*s).id) + (x));
}
pub unsafe fn total_2(mut p: *const u8, mut n: i32) -> i32 {
    let mut t: i32 = 0;
    'loop_: while (n.postfix_dec() != 0) {
        t += ((*p.postfix_inc()) as i32);
    }
    return t;
}
pub unsafe fn fill_3(mut row: *mut u8, mut v: i32, mut n: i32) {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                (*row.offset((i) as isize)) = (v as u8);
            }
            i.prefix_inc();
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut alloc: Option<unsafe fn(*mut ::libc::c_void, usize, usize) -> *mut ::libc::c_void> =
        Some(zalloc_0 as unsafe fn(*mut ::libc::c_void, usize, usize) -> *mut ::libc::c_void);
    let mut s: *mut state = ((alloc).unwrap()(
        (0 as *mut ::libc::c_void),
        1_usize,
        ::std::mem::size_of::<state>(),
    ) as *mut state);
    (*s).id = 4;
    match ({ 5_u32 }, &mut ((*s).__bits0)) {
        (__tmp_0, __tmp_1) => {
            (*__tmp_1).set_bits::<u32>(0, 3, __tmp_0);
        }
    };
    match ({ 1000_u32 }, &mut ((*s).__bits0)) {
        (__tmp_2, __tmp_3) => {
            (*__tmp_3).set_bits::<u32>(3, 29, __tmp_2);
        }
    };
    ((*s).fn_) = Some(add_1 as unsafe fn(*mut state, i32) -> i32);
    (*s).next = s;
    {
        let mut t: i32 = 0;
        'loop_: while ((t) < (6)) {
            'for_body: {
                {
                    let mut v: i32 = 0;
                    'loop_: while ((v) < (258)) {
                        'for_body: {
                            (*s).codes[(t) as usize][(v) as usize] = (((t) * (v)) as u8);
                        }
                        v.prefix_inc();
                    }
                }
            }
            t.prefix_inc();
        }
    }
    (*s).cube[(1) as usize][(2) as usize][(3) as usize] = 77_u16;
    (*s).cube[(1) as usize][(2) as usize][(3) as usize].postfix_inc();
    (*s).cube[(0) as usize][(1) as usize][(2) as usize] =
        (((*s).cube[(0) as usize][(1) as usize][(2) as usize] as i32) + 5) as u16;
    (*s).grid[(1) as usize][(0) as usize].a = (-3_i32 as i16);
    (*s).grid[(1) as usize][(0) as usize].tag[(2) as usize] = (('z' as i32) as libc::c_char);
    (*s).one = (*s).grid[(1) as usize][(0) as usize];
    (*s).one.a = (((*s).one.a as i32) * 2) as i16;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (500)) {
            'for_body: {
                (*s).big[(i) as usize] = ((i as f64) * (0.5_f64));
            }
            i.prefix_inc();
        }
    }
    fill_3((*s).codes[(2) as usize].as_mut_ptr(), 1, 258);
    fill_3(
        (&mut (*s).codes[(3) as usize][(250) as usize] as *mut u8),
        9,
        8,
    );
    {
        let mut __tmp_4 = {
            ((&mut (*s).cube[(0) as usize][(0) as usize] as *mut [u16; 4]) as *mut ::libc::c_void)
        };
        let byte_0 = (__tmp_4) as *mut u8;
        for offset in 0..((::std::mem::size_of::<[u16; 4]>() as usize).wrapping_mul(4_usize)) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_4)
    };
    libc::printf(
        (c"%d %u %u %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*(*s).next).id),
        ((*s).__bits0.bits::<u32>(0, 3) as i32),
        ((*s).__bits0.bits::<u32>(3, 29) as i32),
        ({
            let _arg0: *mut state = s;
            ((*s).fn_).unwrap()(_arg0, 3)
        }),
    );
    libc::printf(
        (c"%d %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (total_2(((*s).codes[(2) as usize].as_mut_ptr()).cast_const(), 258)),
        (total_2(((*s).codes[(3) as usize].as_mut_ptr()).cast_const(), 258)),
        ((*s).codes[(5) as usize][(51) as usize] as i32),
        ((*(*(*s).next).next).codes[(4) as usize][(4) as usize] as i32),
    );
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*s).cube[(1) as usize][(2) as usize][(3) as usize] as i32),
        ((*s).cube[(0) as usize][(1) as usize][(2) as usize] as i32),
        ((*s).cube[(1) as usize][(0) as usize][(0) as usize] as i32),
    );
    libc::printf(
        (c"%d %c %d %c\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*s).grid[(1) as usize][(0) as usize].a as i32),
        ((*s).grid[(1) as usize][(0) as usize].tag[(2) as usize] as i32),
        ((*s).one.a as i32),
        ((*s).one.tag[(2) as usize] as i32),
    );
    let mut plane: *mut [u16; 4] = (*s).cube[(1) as usize].as_mut_ptr();
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*plane.offset((2) as isize))[(3) as usize] as i32),
    );
    let mut sum: f64 = 0_f64;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (500)) {
            'for_body: {
                sum += (*s).big[(i) as usize];
            }
            i.prefix_inc();
        }
    }
    libc::printf(
        (c"%g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sum),
    );
    let mut slot: *mut *mut ::libc::FILE =
        (c_malloc(((::std::mem::size_of::<*mut ::libc::FILE>() as usize).wrapping_mul(2_usize)))
            as *mut *mut ::libc::FILE);
    (*slot.offset((1) as isize)) = c_stdout();
    libc::fprintf(
        (*slot.offset((1) as isize)) as *mut ::libc::FILE,
        (c"stream\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
    );
    c_free((slot as *mut ::libc::c_void));
    c_free((s as *mut ::libc::c_void));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
