#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut table_0: std::cell::LazyCell<[Option<unsafe fn() -> i32>; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            Some(getppid_pointer_1 as unsafe fn() -> i32),
            Some(getpid_pointer_2 as unsafe fn() -> i32),
            Some(getppid_pointer_1 as unsafe fn() -> i32),
        ]
    });
pub unsafe fn choose_3(mut parent: i32) -> Option<unsafe fn() -> i32> {
    return if (parent != 0) {
        Some(getppid_pointer_1 as unsafe fn() -> i32)
    } else {
        Some(getpid_pointer_2 as unsafe fn() -> i32)
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut table_0))[(0) as usize])
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut table_0))[(2) as usize]))
            as i32),
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut table_0))[(0) as usize])
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut table_0))[(1) as usize]))
            as i32),
        (((choose_3(1))
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut table_0))[(0) as usize]))
            as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((choose_3(0)).unwrap()()) == (libc::getpid())) as i32),
    );
    let mut bits: Option<unsafe fn(i32) -> i32> = Some(ffs_foreign as unsafe fn(i32) -> i32);
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((bits).unwrap()(8)),
        (((bits) == (Some(ffs_foreign as unsafe fn(i32) -> i32))) as i32),
    );
    let mut load: Option<unsafe fn(*mut f64, i32) -> i32> =
        Some(getloadavg_foreign as unsafe fn(*mut f64, i32) -> i32);
    let mut x: [f64; 3] = [0_f64; 3];
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((load).unwrap()(x.as_mut_ptr(), 3)),
        (((load) == (Some(getloadavg_foreign as unsafe fn(*mut f64, i32) -> i32))) as i32),
    );
    return 0;
}
pub unsafe fn getppid_pointer_1() -> i32 {
    return libc::getppid();
}
pub unsafe fn getpid_pointer_2() -> i32 {
    return libc::getpid();
}
::libcc2rs::foreign_function_unsafe!(ffs_foreign = ffs(a0: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(getloadavg_foreign = getloadavg(a0: *mut f64 , a1: i32 , ) -> i32 );
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const table_0);
}
