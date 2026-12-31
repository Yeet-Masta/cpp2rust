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
pub struct __jmp_buf_tag {
    pub __target: [u64; 2],
    pub __mask_was_saved: i32,
    pub __saved_mask: u64,
}
pub unsafe fn __cpp2rust_save_mask_0(mut env: *mut __jmp_buf_tag, mut save: i32) -> *mut u64 {
    (*env).__mask_was_saved = save;
    if (save != 0) {
        let mut error: i32 = 0;
        (*env).__saved_mask = {
            let (__mask, __error) = libcc2rs::signal_mask((-1_i32), (0_u64));
            (&mut error as *mut i32).write(__error);
            __mask
        };
    }
    return (*env).__target.as_mut_ptr();
}
pub unsafe fn longjmp_1(mut env: *mut __jmp_buf_tag, mut value: i32) {
    if ((*env).__mask_was_saved != 0) {
        let mut error: i32 = 0;
        {
            let (__mask, __error) = libcc2rs::signal_mask((2), ((*env).__saved_mask));
            (&mut error as *mut i32).write(__error);
            __mask
        };
    }
    libcc2rs::long_jump(
        ((*env).__target[(0) as usize]),
        ((*env).__target[(1) as usize]),
        (value),
    );
}
pub unsafe fn siglongjmp_2(mut env: *mut __jmp_buf_tag, mut value: i32) {
    longjmp_1(env, value);
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __sigset_t_struct {
    pub __val: [u64; 16],
}
pub unsafe fn sigemptyset_3(mut set: *mut __sigset_t_struct) -> i32 {
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize)
            < ((::std::mem::size_of::<[u64; 16]>() as usize)
                .wrapping_div((::std::mem::size_of::<u64>() as usize))))
        {
            'for_body: {
                (*set).__val[(i) as usize] = 0_u64;
            }
            i.prefix_inc();
        }
    }
    return 0;
}
pub unsafe fn sigismember_4(mut set: *const __sigset_t_struct, mut sig: i32) -> i32 {
    if (((sig) < (1)) || ((sig) > (64))) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return -1_i32;
    }
    return (((((*set).__val[(0) as usize]) >> ((sig) - (1))) & (1_u64)) as i32);
}
pub unsafe fn pthread_sigmask_5(
    mut how: i32,
    mut set: *const __sigset_t_struct,
    mut old: *mut __sigset_t_struct,
) -> i32 {
    let mut error: i32 = 0;
    let mut mask: u64 = {
        let (__mask, __error) = libcc2rs::signal_mask(
            (if !(set).is_null() { how } else { -1_i32 }),
            (if !(set).is_null() {
                (*set).__val[(0) as usize]
            } else {
                0_u64
            }),
        );
        (&mut error as *mut i32).write(__error);
        __mask
    };
    if ((!(error != 0)) && (!(old).is_null())) {
        sigemptyset_3(old);
        (*old).__val[(0) as usize] = mask;
    }
    return error;
}
pub unsafe fn sigprocmask_6(
    mut how: i32,
    mut set: *const __sigset_t_struct,
    mut old: *mut __sigset_t_struct,
) -> i32 {
    let mut error: i32 = pthread_sigmask_5(how, set, old);
    if (error != 0) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = error;
        return -1_i32;
    }
    return 0;
}
pub static mut env_7: std::cell::LazyCell<[__jmp_buf_tag; 1]> =
    std::cell::LazyCell::new(|| unsafe { [<__jmp_buf_tag>::default(); 1] });
pub static mut senv_8: std::cell::LazyCell<[__jmp_buf_tag; 1]> =
    std::cell::LazyCell::new(|| unsafe { [<__jmp_buf_tag>::default(); 1] });
pub unsafe fn deep_9(mut n: i32) {
    if ((n) == (0)) {
        longjmp_1(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut env_7)).as_mut_ptr(),
            7,
        );
    }
    deep_9(((n) - (1)));
}
pub unsafe fn simple_10() -> i32 {
    let mut r: i32 = 0_i32;
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<i32>(|| unsafe {
            goto_block!({
                '__entry: {
                    if __jumps.enters(0) {
                        goto!('__setjmp_1);
                    }
                }
                '__setjmp_1: {
                    r = __jumps.set_unsafe(
                        0,
                        __cpp2rust_save_mask_0(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut env_7)).as_mut_ptr(),
                            0,
                        ),
                    );
                    if (r != 0) {
                        return ::libcc2rs::Flow::Return(((r) + (100)));
                    }
                    deep_9(5);
                    return ::libcc2rs::Flow::Return(0);
                }
            });
            ::libcc2rs::Flow::Next
        }) {
            None => {}
            Some(::libcc2rs::Flow::Next) => break,
            Some(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            _ => unreachable!(),
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn counted_11() -> i32 {
    let mut count: i32 = 0_i32;
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<i32>(|| unsafe {
            goto_block!({
                '__entry: {
                    if __jumps.enters(0) {
                        goto!('__setjmp_1);
                    }
                    count = 0;
                }
                '__setjmp_1: {
                    'switch: {
                        match {
                            __jumps.set_unsafe(
                                0,
                                __cpp2rust_save_mask_0(
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut env_7))
                                        .as_mut_ptr(),
                                    0,
                                ),
                            )
                        } {
                            __v if __v == 0 => {
                                libc::puts(((c"zero".as_ptr().cast_mut()).cast_const()));
                                break 'switch;
                            }
                            __v if __v == 1 => {
                                libc::puts(((c"one".as_ptr().cast_mut()).cast_const()));
                                break 'switch;
                            }
                            _ => {
                                libc::puts(((c"more".as_ptr().cast_mut()).cast_const()));
                                break 'switch;
                            }
                        }
                    };
                    if ((::libcc2rs::volatile_load_unsafe(&mut count)) < (3)) {
                        let mut c: i32 = ::libcc2rs::volatile_load_unsafe(&mut count);
                        ::libcc2rs::volatile_store_unsafe(&mut count, ((c) + (1)));
                        longjmp_1(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut env_7)).as_mut_ptr(),
                            c,
                        );
                    }
                    return ::libcc2rs::Flow::Return(::libcc2rs::volatile_load_unsafe(&mut count));
                }
            });
            ::libcc2rs::Flow::Next
        }) {
            None => {}
            Some(::libcc2rs::Flow::Next) => break,
            Some(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            _ => unreachable!(),
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn in_loop_12() -> i32 {
    let mut total: i32 = 0_i32;
    let mut i: i32 = 0_i32;
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<i32>(|| unsafe {
            goto_block!({
                '__entry: {
                    if __jumps.enters(0) {
                        goto!('__setjmp_1);
                    }
                    total = 0;
                    i = 0;
                }
                '__l0: {
                    if !((::libcc2rs::volatile_load_unsafe(&mut i)) < (4)) {
                        goto!('__l2);
                    }
                }
                '__setjmp_1: {
                    if ((__jumps.set_unsafe(
                        0,
                        __cpp2rust_save_mask_0(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut env_7)).as_mut_ptr(),
                            0,
                        ),
                    )) == (0))
                    {
                        if (((::libcc2rs::volatile_load_unsafe(&mut i)) % (2)) != 0) {
                            longjmp_1(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut env_7))
                                    .as_mut_ptr(),
                                1,
                            );
                        }
                        total += 10;
                    } else {
                        total += 1;
                        goto!('__l1);
                    }
                    total += 100;
                }
                '__l1: {
                    i.postfix_inc();
                    goto!('__l0);
                }
                '__l2: {
                    return ::libcc2rs::Flow::Return(total);
                }
            });
            ::libcc2rs::Flow::Next
        }) {
            None => {}
            Some(::libcc2rs::Flow::Next) => break,
            Some(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            _ => unreachable!(),
        }
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct error {
    pub buf: [__jmp_buf_tag; 1],
    pub msg: *const libc::c_char,
}
pub unsafe fn fail_13(mut e: *mut error, mut m: *const libc::c_char) {
    (*e).msg = m;
    longjmp_1((*e).buf.as_mut_ptr(), 1);
}
pub unsafe fn parse_14(mut e: *mut error, mut s: *const libc::c_char) -> i32 {
    let mut v: i32 = 0;
    if !((*s) != 0) {
        fail_13(e, (c"empty".as_ptr().cast_mut()).cast_const());
    }
    'loop_: while ((*s) != 0) {
        if ((((*s) as i32) < ('0' as i32)) || (((*s) as i32) > ('9' as i32))) {
            fail_13(e, (c"digit".as_ptr().cast_mut()).cast_const());
        }
        v = (((v) * (10)) + (((*s.postfix_inc()) as i32) - ('0' as i32)));
    }
    return v;
}
pub unsafe fn nested_15(mut s: *const libc::c_char) -> i32 {
    let mut outer: error = <error>::default();
    let mut inner: error = <error>::default();
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<i32>(|| unsafe {
            goto_block!({
                '__entry: {
                    if __jumps.enters(0) {
                        goto!('__setjmp_1);
                    }
                    if __jumps.enters(1) {
                        goto!('__setjmp_2);
                    };
                }
                '__setjmp_1: {
                    if (__jumps.set_unsafe(0, __cpp2rust_save_mask_0(outer.buf.as_mut_ptr(), 0))
                        != 0)
                    {
                        libc::printf(
                            (c"outer %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                            (outer.msg),
                        );
                        return ::libcc2rs::Flow::Return(-1_i32);
                    }
                }
                '__setjmp_2: {
                    if !(__jumps.set_unsafe(1, __cpp2rust_save_mask_0(inner.buf.as_mut_ptr(), 0))
                        != 0)
                    {
                        let mut v: i32 = parse_14((&mut inner as *mut error), s);
                        libc::printf(
                            (c"value %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                            (v),
                        );
                        return ::libcc2rs::Flow::Return(v);
                    }
                    libc::printf(
                        (c"inner %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                        (inner.msg),
                    );
                    fail_13(
                        (&mut outer as *mut error),
                        (c"again".as_ptr().cast_mut()).cast_const(),
                    );
                    return ::libcc2rs::Flow::Return(0);
                }
            });
            ::libcc2rs::Flow::Next
        }) {
            None => {}
            Some(::libcc2rs::Flow::Next) => break,
            Some(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            _ => unreachable!(),
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn handler_16(mut s: i32) {
    siglongjmp_2(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut senv_8)).as_mut_ptr(),
        s,
    );
}
pub unsafe fn from_signal_17() -> i32 {
    let mut s: i32 = 0_i32;
    let mut set: __sigset_t_struct = <__sigset_t_struct>::default();
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<i32>(|| unsafe {
            goto_block!({
                '__entry: {
                    if __jumps.enters(0) {
                        goto!('__setjmp_1);
                    }
                    libcc2rs::set_signal_handler_unsafe((10), (Some(handler_16 as unsafe fn(i32))));
                }
                '__setjmp_1: {
                    s = __jumps.set_unsafe(
                        0,
                        __cpp2rust_save_mask_0(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut senv_8)).as_mut_ptr(),
                            1,
                        ),
                    );
                    if ((s) == (0)) {
                        libcc2rs::raise_signal_unsafe((10));
                        return ::libcc2rs::Flow::Return(-1_i32);
                    };
                    sigprocmask_6(0, std::ptr::null(), (&mut set as *mut __sigset_t_struct));
                    return ::libcc2rs::Flow::Return(
                        ((((s) == (10))
                            && (!(sigismember_4(
                                (&mut set as *mut __sigset_t_struct).cast_const(),
                                10,
                            ) != 0))) as i32),
                    );
                }
            });
            ::libcc2rs::Flow::Next
        }) {
            None => {}
            Some(::libcc2rs::Flow::Next) => break,
            Some(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            _ => unreachable!(),
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn loops_18() -> i32 {
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<i32>(|| unsafe {
            goto_block!({
                '__entry: {
                    if __jumps.enters(0) {
                        goto!('__setjmp_1);
                    }
                }
                '__setjmp_1: {
                    'loop_: while ((__jumps.set_unsafe(
                        0,
                        __cpp2rust_save_mask_0(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut env_7)).as_mut_ptr(),
                            0,
                        ),
                    )) < (3))
                    {
                        longjmp_1(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut env_7)).as_mut_ptr(),
                            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut n_19)).prefix_inc()),
                        );
                    }
                    return ::libcc2rs::Flow::Return(9);
                }
            });
            ::libcc2rs::Flow::Next
        }) {
            None => {}
            Some(::libcc2rs::Flow::Next) => break,
            Some(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            _ => unreachable!(),
        }
    }
    panic!("ub: non-void function does not return a value")
}
static mut n_19: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn none_20() {
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<()>(|| unsafe {
            goto_block!({
                '__entry: {
                    if __jumps.enters(0) {
                        goto!('__setjmp_1);
                    }
                }
                '__setjmp_1: {
                    if (__jumps.set_unsafe(
                        0,
                        __cpp2rust_save_mask_0(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut env_7)).as_mut_ptr(),
                            0,
                        ),
                    ) != 0)
                    {
                        libc::puts(((c"back".as_ptr().cast_mut()).cast_const()));
                        return ::libcc2rs::Flow::Return(());
                    }
                    longjmp_1(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut env_7)).as_mut_ptr(),
                        0,
                    );
                }
            });
            ::libcc2rs::Flow::Next
        }) {
            None => {}
            Some(::libcc2rs::Flow::Next) => break,
            Some(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            _ => unreachable!(),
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
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<()>(|| unsafe {
            goto_block!({
                '__entry: {
                    if __jumps.enters(0) {
                        goto!('__setjmp_1);
                    }
                    libc::printf(
                        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                        (simple_10()),
                    );
                    libc::printf(
                        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                        (counted_11()),
                    );
                    libc::printf(
                        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                        (in_loop_12()),
                    );
                    nested_15((c"12".as_ptr().cast_mut()).cast_const());
                    nested_15((c"".as_ptr().cast_mut()).cast_const());
                    nested_15((c"1x".as_ptr().cast_mut()).cast_const());
                    libc::printf(
                        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                        (from_signal_17()),
                    );
                    libc::printf(
                        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                        (loops_18()),
                    );
                    none_20();
                }
                '__setjmp_1: {
                    if (__jumps.set_unsafe(
                        0,
                        __cpp2rust_save_mask_0(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut env_7)).as_mut_ptr(),
                            0,
                        ),
                    ) != 0)
                    {
                        libcc2rs::cpp2rust_exit((0));
                    }
                    deep_9(2);
                }
            });
            ::libcc2rs::Flow::Next
        }) {
            None => {}
            Some(::libcc2rs::Flow::Next) => break,
            _ => unreachable!(),
        }
    }
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const env_7);
    std::cell::LazyCell::force(&*&raw const senv_8);
}
