#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut a_0: std::cell::LazyCell<[[libc::c_char; 3]; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        [std::mem::transmute(*b"123"), std::mem::transmute(*b"xyz")]
    });
pub static mut g_1: std::cell::LazyCell<[[i32; 2]; 3]> =
    std::cell::LazyCell::new(|| unsafe { [[1, 2], [3, 4], [5, 6]] });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut b: [libc::c_char; 6] = [0 as libc::c_char; 6];
    let mut h: [i32; 6] = [0_i32; 6];
    {
        let mut __tmp_0 = { b.as_mut_ptr() as *mut ::libc::c_void };
        if (6_usize) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut a_0)).as_mut_ptr()
                    as *const ::libc::c_void,
                __tmp_0,
                6_usize,
            )
        }
        (__tmp_0)
    };
    libc::printf(
        (c"%.6s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        b.as_mut_ptr(),
    );
    {
        let mut __tmp_1 = { h.as_mut_ptr() as *mut ::libc::c_void };
        if (::std::mem::size_of::<[[i32; 2]; 3]>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut g_1)).as_mut_ptr()
                    as *const ::libc::c_void,
                __tmp_1,
                ::std::mem::size_of::<[[i32; 2]; 3]>(),
            )
        }
        (__tmp_1)
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        h[(5) as usize],
    );
    {
        let mut __tmp_2 = { h.as_mut_ptr() as *mut ::libc::c_void };
        if ((3_usize).wrapping_mul(::std::mem::size_of::<i32>() as usize)) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut g_1)).as_mut_ptr()
                    as *const ::libc::c_void,
                __tmp_2,
                (3_usize).wrapping_mul(::std::mem::size_of::<i32>() as usize),
            )
        }
        (__tmp_2)
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        h[(2) as usize],
    );
    {
        let mut __tmp_3 = { h.as_mut_ptr() as *const ::libc::c_void };
        if ((5_usize).wrapping_mul(::std::mem::size_of::<i32>() as usize)) != 0 {
            ::std::ptr::copy_nonoverlapping(
                __tmp_3,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut g_1)).as_mut_ptr()
                    as *mut ::libc::c_void,
                (5_usize).wrapping_mul(::std::mem::size_of::<i32>() as usize),
            )
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut g_1)).as_mut_ptr() as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut g_1)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..((3_usize).wrapping_mul(::std::mem::size_of::<i32>() as usize)) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut g_1)).as_mut_ptr() as *mut ::libc::c_void)
    };
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut g_1))[(1) as usize][(0) as usize],
        (*std::cell::LazyCell::force_mut(&mut *&raw mut g_1))[(1) as usize][(1) as usize],
    );
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut g_1)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..(::std::mem::size_of::<[[i32; 2]; 3]>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut g_1)).as_mut_ptr() as *mut ::libc::c_void)
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut g_1))[(2) as usize][(1) as usize],
    );
    {
        let mut __tmp_4 = { b.as_mut_ptr() as *mut ::libc::c_void };
        if (4_usize) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut a_0)).as_mut_ptr()
                    as *const ::libc::c_void,
                __tmp_4,
                4_usize,
            )
        }
        (__tmp_4)
    };
    return ((b[(3) as usize] as i32) != ('x' as i32)) as i32;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const a_0);
    std::cell::LazyCell::force(&*&raw const g_1);
}
