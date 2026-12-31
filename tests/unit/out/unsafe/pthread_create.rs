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
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_internal_list {
    pub __prev: *mut __pthread_internal_list,
    pub __next: *mut __pthread_internal_list,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_mutex_s {
    pub __lock: i32,
    pub __count: u32,
    pub __owner: i32,
    pub __nusers: u32,
    pub __kind: i32,
    pub __spins: i16,
    pub __elision: i16,
    pub __list: __pthread_internal_list,
}
pub static mut m_0: libcc2rs::LazyStatic<::libc::pthread_mutex_t> =
    libcc2rs::LazyStatic::new(|| unsafe { std::mem::zeroed() });
pub static mut n_1: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub unsafe fn work_2(mut p: *mut ::libc::c_void) -> *mut ::libc::c_void {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (100)) {
            'for_body: {
                libc::pthread_mutex_lock(
                    (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_0))
                        as *mut ::libc::pthread_mutex_t),
                );
                (*libcc2rs::LazyStatic::get(&raw mut n_1)) += (*(p as *mut i32));
                libc::pthread_mutex_unlock(
                    (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_0))
                        as *mut ::libc::pthread_mutex_t),
                );
            }
            i.postfix_inc();
        }
    }
    return p;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut t: [u64; 2] = [0_u64; 2];
    let mut a: [i32; 2] = [1, 2];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                libcc2rs::c_pthread_create_unsafe(
                    (&mut t[(i) as usize] as *mut u64),
                    (std::ptr::null()),
                    (Some(work_2 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void)),
                    ((&mut a[(i) as usize] as *mut i32) as *mut ::libc::c_void),
                );
            }
            i.postfix_inc();
        }
    }
    let mut r: *mut ::libc::c_void = std::ptr::null_mut();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                libc::pthread_join((t[(i) as usize]), (&mut r as *mut *mut ::libc::c_void));
            }
            i.postfix_inc();
        }
    }
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*libcc2rs::LazyStatic::get(&raw mut n_1)),
        (*(r as *mut i32)),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut m_0);
    libcc2rs::LazyStatic::get(&raw mut n_1);
}
