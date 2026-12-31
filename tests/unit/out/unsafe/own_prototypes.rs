#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn cmp_0(mut a: *const ::libc::c_void, mut b: *const ::libc::c_void) -> i32 {
    return ((*(a as *const i32)) - (*(b as *const i32)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut b: [libc::c_char; 20] = [(0 as libc::c_char); 20];
    let mut v: [i32; 3] = [3, 1, 2];
    libc::qsort(
        (v.as_mut_ptr() as *mut ::libc::c_void),
        (3_u64 as usize),
        ((::std::mem::size_of::<i32>() as u64) as usize),
        Some(std::mem::transmute::<
            *const (),
            unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32,
        >(
            (Some(cmp_0 as unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32))
                .expect("ub: null fn pointer call") as *const (),
        )),
    );
    libc::sprintf(
        b.as_mut_ptr() as *mut libc::c_char,
        (c"%d%d%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (v[(0) as usize]),
        (v[(1) as usize]),
        (v[(2) as usize]),
    );
    libc::printf(
        (c"%s %d %c %g %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (b.as_mut_ptr()),
        ((libc::atoi(((b.as_mut_ptr()).cast_const()))) + (1)),
        (if (0..=255).contains(&('a' as i32)) {
            (('a' as i32) as u8).to_ascii_uppercase() as i32
        } else {
            ('a' as i32)
        }),
        ((2_f64).powf((10_f64))),
        ({
            let sa = core::slice::from_raw_parts(
                (b.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                (3_usize as usize),
            );
            let sb = core::slice::from_raw_parts(
                (c"123".as_ptr().cast_mut() as *const ::libc::c_void) as *const u8,
                (3_usize as usize),
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        }),
    );
    libcc2rs::cpp2rust_exit((((libcc2rs::c_rand()) < (0)) as i32));
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
