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
pub struct mq_attr {
    pub mq_flags: i64,
    pub mq_maxmsg: i64,
    pub mq_msgsize: i64,
    pub mq_curmsgs: i64,
    pub __pad: [i64; 4],
}
pub static mut shared_0: libcc2rs::LazyStatic<*mut ::libc::sem_t> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn post_1(mut arg: *mut ::libc::c_void) -> *mut ::libc::c_void {
    libc::sem_post((*libcc2rs::LazyStatic::get(&raw mut shared_0)));
    return arg;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut name: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    libc::snprintf(
        name.as_mut_ptr() as *mut libc::c_char,
        ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
        (c"/cpp2rust-sem-%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((libc::getpid()) as i32),
    );
    (*libcc2rs::LazyStatic::get(&raw mut shared_0)) = libc::sem_open(
        (name.as_mut_ptr()).cast_const() as *const i8,
        ((::libc::O_CREAT) | (::libc::O_EXCL)) as i32,
        (384),
        (1),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((!((*libcc2rs::LazyStatic::get(&raw mut shared_0)).is_null())) as i32),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libc::sem_open(
            (name.as_mut_ptr()).cast_const() as *const i8,
            ((::libc::O_CREAT) | (::libc::O_EXCL)) as i32,
            (384),
            (1),
        ))
        .is_null()) as i32),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EEXIST)) as i32),
    );
    let mut value: i32 = 0_i32;
    libc::sem_getvalue(
        (*libcc2rs::LazyStatic::get(&raw mut shared_0)),
        (&mut value as *mut i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (value),
    );
    libc::sem_wait((*libcc2rs::LazyStatic::get(&raw mut shared_0)));
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::sem_trywait((*libcc2rs::LazyStatic::get(&raw mut shared_0)))),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EAGAIN)) as i32),
    );
    let mut t: u64 = 0_u64;
    libcc2rs::c_pthread_create_unsafe(
        (&mut t as *mut u64),
        (std::ptr::null()),
        (Some(post_1 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void)),
        (std::ptr::null_mut()),
    );
    libc::sem_wait((*libcc2rs::LazyStatic::get(&raw mut shared_0)));
    libc::pthread_join((t), (std::ptr::null_mut()));
    let mut until: ::libc::timespec = std::mem::zeroed();
    libc::clock_gettime(
        (libc::CLOCK_REALTIME),
        (&mut until as *mut ::libc::timespec),
    );
    until.tv_nsec += 1000000_i64;
    if ((until.tv_nsec) >= (1000000000_i64)) {
        until.tv_nsec -= 1000000000_i64;
        until.tv_sec.postfix_inc();
    }
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::sem_timedwait(
            (*libcc2rs::LazyStatic::get(&raw mut shared_0)),
            ((&mut until as *mut ::libc::timespec).cast_const()),
        )),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ETIMEDOUT)) as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sem_close_foreign((*libcc2rs::LazyStatic::get(&raw mut shared_0)))),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sem_unlink_foreign((name.as_mut_ptr()).cast_const())),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sem_unlink_foreign((name.as_mut_ptr()).cast_const())),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ENOENT)) as i32),
    );
    libc::snprintf(
        name.as_mut_ptr() as *mut libc::c_char,
        ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
        (c"/cpp2rust-mq-%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((libc::getpid()) as i32),
    );
    let mut attr: mq_attr = mq_attr {
        mq_flags: 0_i64,
        mq_maxmsg: 4_i64,
        mq_msgsize: 32_i64,
        mq_curmsgs: 0_i64,
        __pad: [0; 4],
    };
    let mut q: i32 = libc::mq_open(
        (name.as_mut_ptr()).cast_const() as *const i8,
        (((::libc::O_CREAT) | (::libc::O_RDWR)) | (::libc::O_NONBLOCK)) as i32,
        (384),
        (&mut attr as *mut mq_attr),
    );
    if ((q) == (-1_i32 as i32)) {
        libc::perror(((c"mq_open".as_ptr().cast_mut()).cast_const()));
        return 1;
    }
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (mq_send_foreign(q, (c"low".as_ptr().cast_mut()).cast_const(), 4_usize, 1_u32)),
        (mq_send_foreign(
            q,
            (c"high".as_ptr().cast_mut()).cast_const(),
            5_usize,
            9_u32,
        )),
    );
    let mut now: mq_attr = <mq_attr>::default();
    mq_getattr_foreign(q, (&mut now as *mut mq_attr));
    libc::printf(
        (c"%ld %ld %ld %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (now.mq_maxmsg),
        (now.mq_msgsize),
        (now.mq_curmsgs),
        ((((now.mq_flags) & (2048_i64)) != (0_i64)) as i32),
    );
    let mut buffer: [libc::c_char; 32] = [(0 as libc::c_char); 32];
    let mut priority: u32 = 0_u32;
    let mut n: isize = ({
        let ___msg_ptr: *mut libc::c_char = buffer.as_mut_ptr();
        let ___msg_len: usize = ::std::mem::size_of::<[libc::c_char; 32]>();
        mq_receive_foreign(q, ___msg_ptr, ___msg_len, (&mut priority as *mut u32))
    });
    libc::printf(
        (c"%zd %s %u\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (n),
        (buffer.as_mut_ptr()),
        (priority),
    );
    n = ({
        let ___msg_ptr: *mut libc::c_char = buffer.as_mut_ptr();
        let ___msg_len: usize = ::std::mem::size_of::<[libc::c_char; 32]>();
        mq_receive_foreign(q, ___msg_ptr, ___msg_len, (&mut priority as *mut u32))
    });
    libc::printf(
        (c"%zd %s %u\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (n),
        (buffer.as_mut_ptr()),
        (priority),
    );
    n = ({
        let ___msg_ptr: *mut libc::c_char = buffer.as_mut_ptr();
        let ___msg_len: usize = ::std::mem::size_of::<[libc::c_char; 32]>();
        mq_receive_foreign(q, ___msg_ptr, ___msg_len, std::ptr::null_mut())
    });
    libc::printf(
        (c"%zd %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (n),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EAGAIN)) as i32),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (mq_close_foreign(q)),
        (mq_unlink_foreign((name.as_mut_ptr()).cast_const())),
    );
    return 0;
}
::libcc2rs::foreign_function_unsafe!(sem_close_foreign = sem_close(a0: *mut ::libc::sem_t , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(sem_unlink_foreign = sem_unlink(a0: *const libc::c_char , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(mq_send_foreign = mq_send(a0: i32 , a1: *const libc::c_char , a2: usize , a3: u32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(mq_getattr_foreign = mq_getattr(a0: i32 , a1: *mut mq_attr , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(mq_receive_foreign = mq_receive(a0: i32 , a1: *mut libc::c_char , a2: usize , a3: *mut u32 , ) -> isize );
::libcc2rs::foreign_function_unsafe!(mq_close_foreign = mq_close(a0: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(mq_unlink_foreign = mq_unlink(a0: *const libc::c_char , ) -> i32 );
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut shared_0);
}
