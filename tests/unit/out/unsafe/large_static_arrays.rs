#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut heap_0: libcc2rs::LargeStatic<[libc::c_char; 25165824]> =
    libcc2rs::LargeStatic::new(|__p| unsafe {});
pub static mut grid_1: libcc2rs::LargeStatic<[[i32; 1024]; 2048]> =
    libcc2rs::LargeStatic::new(|__p| unsafe {});
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_2 {
    pub n: i32,
    pub d: [f64; 1048576],
}
pub static mut rec_3: libcc2rs::LargeStatic<anon_2> = libcc2rs::LargeStatic::new(|__p| unsafe {});
pub unsafe fn sieve_4(mut n: i32) -> i32 {
    let mut c: i32 = 0;
    {
        let mut i: i32 = 2;
        'loop_: while (i) <= (n) {
            'for_body: {
                if (*libcc2rs::LargeStatic::get(&raw mut comp_5))[(i) as usize] {
                    break 'for_body;
                }
                c.postfix_inc();
                {
                    let mut j: i64 = (i as i64) * (i as i64);
                    'loop_: while (j) <= (n as i64) {
                        'for_body: {
                            (*libcc2rs::LargeStatic::get(&raw mut comp_5))[(j) as usize] = true;
                        }
                        j += i as i64;
                    }
                }
            }
            i.postfix_inc();
        }
    }
    return c;
}
static mut comp_5: libcc2rs::LargeStatic<[bool; 10000001]> =
    libcc2rs::LargeStatic::new(|__p| unsafe {});
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (*libcc2rs::get_lazy(&raw mut heap_0))
        [(::std::mem::size_of::<[libc::c_char; 25165824]>() as usize).wrapping_sub(1_usize)] =
        3 as libc::c_char;
    (*libcc2rs::get_lazy(&raw mut grid_1))[(2047) as usize][(1023) as usize] = 9;
    (*libcc2rs::LargeStatic::get(&raw mut rec_3)).d[(((1) << (20)) - (1)) as usize] = 1.5_f64;
    (*libcc2rs::LargeStatic::get(&raw mut rec_3)).n = 2;
    {
        let byte_0 =
            ((*libcc2rs::get_lazy(&raw mut heap_0)).as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..(100_usize) {
            *byte_0.offset(offset as isize) = (7) as u8;
        }
        ((*libcc2rs::get_lazy(&raw mut heap_0)).as_mut_ptr() as *mut ::libc::c_void)
    };
    libc::printf(
        (c"%d %d %d %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*libcc2rs::get_lazy(&raw mut heap_0))
            [(::std::mem::size_of::<[libc::c_char; 25165824]>() as usize).wrapping_sub(1_usize)]
            as i32,
        (*libcc2rs::get_lazy(&raw mut heap_0))[(99) as usize] as i32,
        (*libcc2rs::get_lazy(&raw mut grid_1))[(2047) as usize][(1023) as usize],
        (*libcc2rs::LargeStatic::get(&raw mut rec_3)).d[(((1) << (20)) - (1)) as usize],
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        sieve_4(100000),
    );
    let mut local: [i32; 300000] = [0_i32; 300000];
    {
        let mut __tmp_0 = { local.as_mut_ptr() as *mut ::libc::c_void };
        let byte_0 = (__tmp_0) as *mut u8;
        for offset in 0..(::std::mem::size_of::<[i32; 300000]>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_0)
    };
    local[(299999) as usize] = 5;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        local[(299999) as usize],
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::get_lazy(&raw mut heap_0);
    libcc2rs::get_lazy(&raw mut grid_1);
    libcc2rs::LargeStatic::get(&raw mut rec_3);
}
