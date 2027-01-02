#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn adr_0(x: *mut [i32; 3]) -> *mut [i32; 3] {
    return x;
}
pub unsafe fn adr2_1(x: *mut [i32; 3]) -> *mut [i32; 3] {
    return x;
}
pub unsafe fn adr3_2(x: *const [i32; 3]) -> *const [i32; 3] {
    return x;
}
pub static mut arr_3: std::cell::LazyCell<[i32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [1, 2, 3] });
pub static mut g_4: std::cell::LazyCell<[[i32; 3]; 2]> =
    std::cell::LazyCell::new(|| unsafe { [[1, 2, 3], [4, 5, 6]] });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut p: *mut [i32; 3] = adr_0(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut arr_3)));
    (*p)[(1) as usize] = 7;
    let mut q: *mut [i32; 3] = adr2_1(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut arr_3)));
    (*q)[(2) as usize] = 8;
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut arr_3))[(1) as usize],
        (*std::cell::LazyCell::force_mut(&mut *&raw mut arr_3))[(2) as usize],
        ((p) == (q)) as i32,
    );
    let mut r: *mut [i32; 3] =
        adr2_1(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut g_4))[(1) as usize]);
    r.prefix_dec();
    libc::printf(
        c"%d %zu\n".as_ptr() as *const libc::c_char,
        (*r)[(0) as usize],
        ::std::mem::size_of::<[i32; 3]>(),
    );
    let mut s: *const [i32; 3] =
        adr3_2(&(*std::cell::LazyCell::force_mut(&mut *&raw mut g_4))[(1) as usize]);
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (*s)[(2) as usize]);
    let mut loc: [i32; 3] = [4, 5, 6];
    let mut t: *mut [i32; 3] = &mut loc as *mut [i32; 3];
    (*t)[(0) as usize] = 1;
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, loc[(0) as usize]);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((adr2_1(&mut loc)) == (adr_0(&mut loc))) as i32,
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const arr_3);
    std::cell::LazyCell::force(&*&raw const g_4);
}
