#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut s_0: std::cell::LazyCell<[i32; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0, 1, 2, 3] });
pub static mut hash_1: std::cell::LazyCell<[i32; 8]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 8] });
pub static mut count_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn get_3(mut i: i32) -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut s_0))[(i) as usize];
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut l: [i32; 4] = [0, 1, 2, 3];
    (*std::cell::LazyCell::force_mut(&mut *&raw mut s_0))
        [((1) + ((*std::cell::LazyCell::force_mut(&mut *&raw mut s_0))[(1) as usize])) as usize] =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut s_0))[(1) as usize];
    (*std::cell::LazyCell::force_mut(&mut *&raw mut s_0))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut s_0))[(0) as usize]) as usize] = 7;
    l[((1) + (l[(1) as usize])) as usize] = l[(1) as usize];
    l[(l[(0) as usize]) as usize] = 7;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut s_0))[(get_3(1)) as usize] = 9;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut s_0))[((get_3(1)) & (3)) as usize] += get_3(2);
    (*libcc2rs::get_lazy(&raw mut hash_1))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut count_2)).postfix_inc()) as usize] =
        *std::cell::LazyCell::force_mut(&mut *&raw mut count_2);
    (*libcc2rs::get_lazy(&raw mut hash_1))
        [(((*libcc2rs::get_lazy(&raw mut hash_1))[(0) as usize]) + (1)) as usize] += 5;
    l[(l[(1) as usize]) as usize].postfix_inc();
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (4) {
            'for_body: {
                libc::printf(
                    (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut s_0))[(i) as usize],
                    l[(i) as usize],
                    (*libcc2rs::get_lazy(&raw mut hash_1))[(i) as usize],
                );
            }
            i.postfix_inc();
        }
    }
    return 0;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct T {
    pub k: i32,
    pub tab: [i32; 4],
    pub m: [[i32; 3]; 3],
}
pub static mut t_4: std::cell::LazyCell<T> = std::cell::LazyCell::new(|| unsafe { <T>::default() });
pub static mut tp_5: std::cell::LazyCell<*mut T> = std::cell::LazyCell::new(|| unsafe {
    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut t_4)) as *mut T
});
pub unsafe fn more_6(mut q: *mut T) {
    let mut boxed: [i32; 4] = [3, 2, 1, 0];
    let mut bp: *mut i32 = boxed.as_mut_ptr();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut grid_7))[((*std::cell::LazyCell::force_mut(
        &mut *&raw mut grid_7,
    ))[(0) as usize][(0) as usize])
        as usize][((*std::cell::LazyCell::force_mut(&mut *&raw mut grid_7))[(1) as usize]
        [(2) as usize]) as usize] +=
        (*std::cell::LazyCell::force_mut(&mut *&raw mut grid_7))[(0) as usize][(1) as usize];
    (*std::cell::LazyCell::force_mut(&mut *&raw mut grid_7))[(get_3(1)) as usize]
        [(((*std::cell::LazyCell::force_mut(&mut *&raw mut grid_7))[(1) as usize][(2) as usize])
            - (2)) as usize]
        .postfix_inc();
    (*q).tab[(((*q).k) + (1)) as usize] = 5;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut t_4)).tab[(((*std::cell::LazyCell::force_mut(
        &mut *&raw mut t_4,
    ))
    .tab[(1) as usize])
        - (3)) as usize] = (*std::cell::LazyCell::force_mut(&mut *&raw mut t_4)).tab[(1) as usize];
    (*std::cell::LazyCell::force_mut(&mut *&raw mut t_4)).m
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut t_4)).k) as usize]
        [(((*std::cell::LazyCell::force_mut(&mut *&raw mut t_4)).tab[(2) as usize]) - (4))
            as usize]
        .postfix_dec();
    boxed[(*bp.offset((3) as isize)) as usize] = 8;
    boxed[((*bp) - (7)) as usize] |= 16;
    boxed[((boxed[(3) as usize]) + (2)) as usize].prefix_dec();
    libc::printf(
        (c"%d %d %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut grid_7))[(1) as usize][(2) as usize],
        (*std::cell::LazyCell::force_mut(&mut *&raw mut t_4)).tab[(1) as usize],
        (*std::cell::LazyCell::force_mut(&mut *&raw mut t_4)).tab[(2) as usize],
        (*std::cell::LazyCell::force_mut(&mut *&raw mut t_4)).m[(0) as usize][(1) as usize],
        ((boxed[(0) as usize]) + ((boxed[(1) as usize]) * (100)))
            + ((boxed[(2) as usize]) * (10000)),
    );
}
static mut grid_7: std::cell::LazyCell<[[i32; 3]; 3]> =
    std::cell::LazyCell::new(|| unsafe { [[1, 2, 0], [0, 1, 2], [0; 3]] });
pub unsafe fn run_8() {
    more_6(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut t_4)) as *mut T);
}
pub unsafe fn __cpp2rust_init_globals() {
    run_8();
    std::cell::LazyCell::force(&*&raw const s_0);
    std::cell::LazyCell::force(&*&raw const hash_1);
    std::cell::LazyCell::force(&*&raw const count_2);
    std::cell::LazyCell::force(&*&raw const t_4);
    std::cell::LazyCell::force(&*&raw const tp_5);
}
