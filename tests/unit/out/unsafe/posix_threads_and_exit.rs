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
pub unsafe fn before_0() {
    libc::printf((c"before\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    libc::fflush((c_stdout()));
}
pub unsafe fn before2_1() {
    libc::printf((c"before2\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    libc::fflush((c_stdout()));
}
pub unsafe fn parent_2() {
    libc::printf((c"parent\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    libc::fflush((c_stdout()));
}
pub unsafe fn child_3() {
    libcc2rs::cpp2rust_quick_exit((4));
}
pub unsafe fn bye_4() {
    libc::printf((c"bye\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
}
pub unsafe fn bye2_5() {
    libc::printf((c"bye2\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    libc::fflush((c_stdout()));
}
pub unsafe fn work_6(mut arg: *mut ::libc::c_void) -> *mut ::libc::c_void {
    let mut name: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    libc::pthread_setname_np(
        (libc::pthread_self()),
        ((c"helper".as_ptr().cast_mut()).cast_const()),
    );
    ({
        let ___buf: *mut libc::c_char = name.as_mut_ptr();
        let ___buflen: usize = ::std::mem::size_of::<[libc::c_char; 16]>();
        pthread_getname_np_foreign(libc::pthread_self(), ___buf, ___buflen)
    });
    libc::printf(
        (c"%s %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (name.as_mut_ptr()),
        (*(arg as *mut i32)),
    );
    pthread_testcancel_foreign();
    return (0 as *mut ::libc::c_void);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut attr: ::libc::pthread_attr_t = std::mem::zeroed();
    let mut size: usize = 0_usize;
    libc::pthread_attr_init((&mut attr as *mut ::libc::pthread_attr_t));
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::pthread_attr_setstacksize(
            (&mut attr as *mut ::libc::pthread_attr_t),
            (((1) << (20)) as usize),
        )),
    );
    pthread_attr_getstacksize_foreign(
        (&mut attr as *mut ::libc::pthread_attr_t).cast_const(),
        (&mut size as *mut usize),
    );
    libc::printf(
        (c"%zu %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (size),
        (((libc::pthread_attr_setstacksize((&mut attr as *mut ::libc::pthread_attr_t), (1_usize)))
            != (0)) as i32),
    );
    let mut old: i32 = 0_i32;
    let mut x: i32 = 5;
    pthread_setcancelstate_foreign((1_i32), (&mut old as *mut i32));
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((old) == (0_i32)) as i32),
    );
    ({
        let ___state: i32 = old;
        let ___oldstate: *mut i32 = (&mut old as *mut i32);
        pthread_setcancelstate_foreign(___state, ___oldstate)
    });
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((old) == (1_i32)) as i32),
    );
    let mut t: u64 = 0_u64;
    libcc2rs::c_pthread_create_unsafe(
        (&mut t as *mut u64),
        ((&mut attr as *mut ::libc::pthread_attr_t).cast_const()),
        (Some(work_6 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void)),
        ((&mut x as *mut i32) as *mut ::libc::c_void),
    );
    libc::pthread_join((t), (std::ptr::null_mut()));
    let mut name: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    libc::pthread_setname_np(
        (libc::pthread_self()),
        ((c"main-thread".as_ptr().cast_mut()).cast_const()),
    );
    ({
        let ___buf: *mut libc::c_char = name.as_mut_ptr();
        let ___buflen: usize = ::std::mem::size_of::<[libc::c_char; 16]>();
        pthread_getname_np_foreign(libc::pthread_self(), ___buf, ___buflen)
    });
    libc::printf(
        (c"%s %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (name.as_mut_ptr()),
        (((libc::pthread_setname_np(
            (libc::pthread_self()),
            ((c"a name that is too long".as_ptr().cast_mut()).cast_const()),
        )) != (0)) as i32),
    );
    let mut f: *mut ::libc::FILE = libc::tmpfile();
    let mut a: [libc::c_char; 4] = std::mem::transmute(*b"abc\0");
    let mut b: [libc::c_char; 5] = std::mem::transmute(*b"defg\0");
    let mut c: [libc::c_char; 8] = [(0 as libc::c_char); 8];
    let mut v: [::libc::iovec; 2] = [
        ({
            let mut __record: ::libc::iovec = std::mem::zeroed();
            __record.iov_base = (a.as_mut_ptr() as *mut ::libc::c_void);
            __record.iov_len = 3_usize;
            __record
        }),
        ({
            let mut __record: ::libc::iovec = std::mem::zeroed();
            __record.iov_base = (b.as_mut_ptr() as *mut ::libc::c_void);
            __record.iov_len = 4_usize;
            __record
        }),
    ];
    libc::printf(
        (c"%zd ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (pwritev_foreign(
            libc::fileno((f)),
            (v.as_mut_ptr()).cast_const(),
            2,
            (2 as ::libc::off_t),
        )),
    );
    let mut r: ::libc::iovec = ({
        let mut __record: ::libc::iovec = std::mem::zeroed();
        __record.iov_base = (c.as_mut_ptr() as *mut ::libc::c_void);
        __record.iov_len = 5_usize;
        __record
    });
    libc::printf(
        (c"%zd %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (preadv_foreign(
            libc::fileno((f)),
            (&mut r as *mut ::libc::iovec).cast_const(),
            1,
            (3 as ::libc::off_t),
        )),
        (c.as_mut_ptr()),
    );
    libc::fclose((f));
    libcc2rs::unsafe_atfork::pthread_atfork(
        (Some(before_0 as unsafe fn())),
        (Some(parent_2 as unsafe fn())),
        (None),
    );
    libcc2rs::unsafe_atfork::pthread_atfork(
        (Some(before2_1 as unsafe fn())),
        (None),
        (Some(child_3 as unsafe fn())),
    );
    libc::fflush((c_stdout()));
    let mut p: i32 = fork_foreign();
    let mut status: i32 = 0_i32;
    libc::waitpid(p as i32, (&mut status as *mut i32) as *mut i32, 0 as i32);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((status) & (65280)) >> (8)),
    );
    libcc2rs::c_at_quick_exit_unsafe((Some(bye2_5 as unsafe fn())));
    libcc2rs::c_at_quick_exit_unsafe((Some(bye_4 as unsafe fn())));
    libcc2rs::c_quick_exit((0));
    0
}
::libcc2rs::foreign_function_unsafe!(pthread_getname_np_foreign = pthread_getname_np(a0: u64 , a1: *mut libc::c_char , a2: usize , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_testcancel_foreign = pthread_testcancel() -> ());
::libcc2rs::foreign_function_unsafe!(pthread_attr_getstacksize_foreign = pthread_attr_getstacksize(a0: *const ::libc::pthread_attr_t , a1: *mut usize , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_setcancelstate_foreign = pthread_setcancelstate(a0: i32 , a1: *mut i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pwritev_foreign = pwritev(a0: i32 , a1: *const ::libc::iovec , a2: i32 , a3: ::libc::off_t , ) -> isize );
::libcc2rs::foreign_function_unsafe!(preadv_foreign = preadv(a0: i32 , a1: *const ::libc::iovec , a2: i32 , a3: ::libc::off_t , ) -> isize );
::libcc2rs::foreign_function_unsafe!(fork_foreign = fork() -> i32 );
pub unsafe fn __cpp2rust_init_globals() {}
