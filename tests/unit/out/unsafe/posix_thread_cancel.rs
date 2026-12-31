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
pub struct anon_0 {
    pub __low: u32,
    pub __high: u32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union __atomic_wide_counter {
    pub __value64: u64,
    pub __value32: anon_0,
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_cond_s {
    pub __wseq: __atomic_wide_counter,
    pub __g1_start: __atomic_wide_counter,
    pub __g_refs: [u32; 2],
    pub __g_size: [u32; 2],
    pub __g1_orig_size: u32,
    pub __wrefs: u32,
    pub __g_signals: [u32; 2],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __cpp2rust_cleanup {
    pub __function: Option<unsafe fn(*mut ::libc::c_void)>,
    pub __arg: *mut ::libc::c_void,
    pub __executes: i32,
}
pub unsafe fn __cpp2rust_clean_up_1(mut cleanup: *mut __cpp2rust_cleanup) {
    if ((*cleanup).__executes != 0) {
        ({
            let _arg0: *mut ::libc::c_void = (*cleanup).__arg;
            ((*cleanup).__function).unwrap()(_arg0)
        });
    }
}
pub static mut order_2: libcc2rs::LazyStatic<[i32; 8]> =
    libcc2rs::LazyStatic::new(|| unsafe { [0_i32; 8] });
pub static mut used_3: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub unsafe fn add_4(mut p: *mut ::libc::c_void) {
    (*libcc2rs::LazyStatic::get(&raw mut order_2))
        [((*libcc2rs::LazyStatic::get(&raw mut used_3)).postfix_inc()) as usize] =
        (*(p as *mut i32));
}
pub static mut one_5: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 1 });
pub static mut two_6: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 2 });
pub static mut three_7: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 3 });
pub static mut fds_8: libcc2rs::LazyStatic<[i32; 2]> =
    libcc2rs::LazyStatic::new(|| unsafe { [0_i32; 2] });
pub unsafe fn reader_9(mut arg: *mut ::libc::c_void) -> *mut ::libc::c_void {
    let mut c: libc::c_char = (0 as libc::c_char);
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut __cleanup: __cpp2rust_cleanup = __cpp2rust_cleanup {
            __function: (Some(add_4 as unsafe fn(*mut ::libc::c_void))),
            __arg: ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut one_5)) as *mut i32)
                as *mut ::libc::c_void),
            __executes: 1,
        };
        let _dtor___cleanup = {
            let __address = (&mut __cleanup as *mut __cpp2rust_cleanup);
            ScopeGuard::new(move || unsafe {
                __cpp2rust_clean_up_1(__address);
            })
        };
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            let mut __cleanup: __cpp2rust_cleanup = __cpp2rust_cleanup {
                __function: (Some(add_4 as unsafe fn(*mut ::libc::c_void))),
                __arg: ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut two_6)) as *mut i32)
                    as *mut ::libc::c_void),
                __executes: 1,
            };
            let _dtor___cleanup = {
                let __address = (&mut __cleanup as *mut __cpp2rust_cleanup);
                ScopeGuard::new(move || unsafe {
                    __cpp2rust_clean_up_1(__address);
                })
            };
            libcc2rs::cancellable(|| unsafe {
                libc::read(
                    ((*libcc2rs::LazyStatic::get(&raw mut fds_8))[(0) as usize]),
                    ((&mut c as *mut libc::c_char) as *mut ::libc::c_void),
                    (1_usize),
                )
            });
            add_4(
                ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut three_7)) as *mut i32)
                    as *mut ::libc::c_void),
            );
            __cleanup.__executes = (1);
        }
        __cleanup.__executes = (1);
    }
    return arg;
}
pub unsafe fn exiter_10(mut arg: *mut ::libc::c_void) -> *mut ::libc::c_void {
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut __cleanup: __cpp2rust_cleanup = __cpp2rust_cleanup {
            __function: (Some(add_4 as unsafe fn(*mut ::libc::c_void))),
            __arg: ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut one_5)) as *mut i32)
                as *mut ::libc::c_void),
            __executes: 1,
        };
        let _dtor___cleanup = {
            let __address = (&mut __cleanup as *mut __cpp2rust_cleanup);
            ScopeGuard::new(move || unsafe {
                __cpp2rust_clean_up_1(__address);
            })
        };
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            let mut __cleanup: __cpp2rust_cleanup = __cpp2rust_cleanup {
                __function: (Some(add_4 as unsafe fn(*mut ::libc::c_void))),
                __arg: ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut two_6)) as *mut i32)
                    as *mut ::libc::c_void),
                __executes: 1,
            };
            let _dtor___cleanup = {
                let __address = (&mut __cleanup as *mut __cpp2rust_cleanup);
                ScopeGuard::new(move || unsafe {
                    __cpp2rust_clean_up_1(__address);
                })
            };
            __cleanup.__executes = (0);
        }
        if !(arg).is_null() {
            libcc2rs::c_pthread_exit_unsafe(
                ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut three_7)) as *mut i32)
                    as *mut ::libc::c_void),
            );
        }
        __cleanup.__executes = (1);
    }
    return ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut two_6)) as *mut i32)
        as *mut ::libc::c_void);
}
pub static mut m_11: libcc2rs::LazyStatic<::libc::pthread_mutex_t> =
    libcc2rs::LazyStatic::new(|| unsafe { std::mem::zeroed() });
pub static mut cv_12: libcc2rs::LazyStatic<::libc::pthread_cond_t> =
    libcc2rs::LazyStatic::new(|| unsafe { std::mem::zeroed() });
pub static mut waiting_13: libcc2rs::LazyStatic<i32> =
    libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub unsafe fn unlock_14(mut p: *mut ::libc::c_void) {
    libc::pthread_mutex_unlock((p as *mut ::libc::pthread_mutex_t));
}
pub unsafe fn waiter_15(mut arg: *mut ::libc::c_void) -> *mut ::libc::c_void {
    libc::pthread_mutex_lock(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_11)) as *mut ::libc::pthread_mutex_t),
    );
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut __cleanup: __cpp2rust_cleanup = __cpp2rust_cleanup {
            __function: (Some(unlock_14 as unsafe fn(*mut ::libc::c_void))),
            __arg: ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_11))
                as *mut ::libc::pthread_mutex_t) as *mut ::libc::c_void),
            __executes: 1,
        };
        let _dtor___cleanup = {
            let __address = (&mut __cleanup as *mut __cpp2rust_cleanup);
            ScopeGuard::new(move || unsafe {
                __cpp2rust_clean_up_1(__address);
            })
        };
        (*libcc2rs::LazyStatic::get(&raw mut waiting_13)) = 1;
        'loop_: while true {
            libcc2rs::cancellable_wait(
                (&raw mut (*libcc2rs::LazyStatic::get(&raw mut cv_12))
                    as *mut ::libc::pthread_cond_t),
                || unsafe {
                    libc::pthread_cond_wait(
                        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut cv_12))
                            as *mut ::libc::pthread_cond_t),
                        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_11))
                            as *mut ::libc::pthread_mutex_t),
                    )
                },
            );
        }
        __cleanup.__executes = (1);
    }
    return arg;
}
pub static mut stop_16: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub unsafe fn spinner_17(mut arg: *mut ::libc::c_void) -> *mut ::libc::c_void {
    let mut old: i32 = 0_i32;
    libcc2rs::c_pthread_setcancelstate_unsafe((1_i32), (&mut old as *mut i32));
    'loop_: while !(::libcc2rs::volatile_load_unsafe(
        &mut (*libcc2rs::LazyStatic::get(&raw mut stop_16)),
    ) != 0)
    {
        libcc2rs::cancellable(|| unsafe { libc::usleep((500_u32)) });
    }
    add_4(
        ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut two_6)) as *mut i32)
            as *mut ::libc::c_void),
    );
    libcc2rs::c_pthread_setcancelstate_unsafe((old), (std::ptr::null_mut()));
    libcc2rs::c_pthread_testcancel_unsafe();
    add_4(
        ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut three_7)) as *mut i32)
            as *mut ::libc::c_void),
    );
    return arg;
}
pub unsafe fn show_18(mut name: *const libc::c_char, mut result: *mut ::libc::c_void) {
    libc::printf(
        (c"%s %s:".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (name),
        (if ((result) == (-1_i32 as *mut ::libc::c_void)) {
            c"cancelled".as_ptr().cast_mut()
        } else {
            if !(result).is_null() {
                c"value".as_ptr().cast_mut()
            } else {
                c"null".as_ptr().cast_mut()
            }
        }),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*libcc2rs::LazyStatic::get(&raw mut used_3))) {
            'for_body: {
                libc::printf(
                    (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    ((*libcc2rs::LazyStatic::get(&raw mut order_2))[(i) as usize]),
                );
            }
            i.prefix_inc();
        }
    }
    libc::puts(((c"".as_ptr().cast_mut()).cast_const()));
    (*libcc2rs::LazyStatic::get(&raw mut used_3)) = 0;
}
pub static mut handled_19: libcc2rs::LazyStatic<i32> =
    libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub static mut handled_by_20: libcc2rs::LazyStatic<u64> =
    libcc2rs::LazyStatic::new(|| unsafe { 0_u64 });
pub unsafe fn h_21(mut s: i32) {
    ::libcc2rs::volatile_store_unsafe(&mut (*libcc2rs::LazyStatic::get(&raw mut handled_19)), s);
    (*libcc2rs::LazyStatic::get(&raw mut handled_by_20)) = libc::pthread_self();
}
pub unsafe fn sleeper_22(mut arg: *mut ::libc::c_void) -> *mut ::libc::c_void {
    'loop_: while !(::libcc2rs::volatile_load_unsafe(
        &mut (*libcc2rs::LazyStatic::get(&raw mut handled_19)),
    ) != 0)
    {
        libcc2rs::cancellable(|| unsafe { libc::usleep((500_u32)) });
    }
    return arg;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut t: u64 = 0_u64;
    let mut r: *mut ::libc::c_void = std::ptr::null_mut();
    libc::pipe(((*libcc2rs::LazyStatic::get(&raw mut fds_8)).as_mut_ptr()));
    libcc2rs::c_pthread_create_unsafe(
        (&mut t as *mut u64),
        (std::ptr::null()),
        (Some(reader_9 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void)),
        (0 as *mut ::libc::c_void),
    );
    libcc2rs::cancellable(|| unsafe { libc::usleep((10000_u32)) });
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libcc2rs::c_pthread_cancel_unsafe((t))),
    );
    libcc2rs::cancellable(|| unsafe {
        libc::pthread_join((t), (&mut r as *mut *mut ::libc::c_void))
    });
    show_18((c"read".as_ptr().cast_mut()).cast_const(), r);
    libcc2rs::c_pthread_create_unsafe(
        (&mut t as *mut u64),
        (std::ptr::null()),
        (Some(exiter_10 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void)),
        ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut one_5)) as *mut i32)
            as *mut ::libc::c_void),
    );
    libcc2rs::cancellable(|| unsafe {
        libc::pthread_join((t), (&mut r as *mut *mut ::libc::c_void))
    });
    show_18((c"exit".as_ptr().cast_mut()).cast_const(), r);
    libcc2rs::c_pthread_create_unsafe(
        (&mut t as *mut u64),
        (std::ptr::null()),
        (Some(exiter_10 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void)),
        (0 as *mut ::libc::c_void),
    );
    libcc2rs::cancellable(|| unsafe {
        libc::pthread_join((t), (&mut r as *mut *mut ::libc::c_void))
    });
    show_18((c"return".as_ptr().cast_mut()).cast_const(), r);
    libcc2rs::c_pthread_create_unsafe(
        (&mut t as *mut u64),
        (std::ptr::null()),
        (Some(waiter_15 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void)),
        (0 as *mut ::libc::c_void),
    );
    'loop_: while true {
        libc::pthread_mutex_lock(
            (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_11)) as *mut ::libc::pthread_mutex_t),
        );
        let mut w: i32 = (*libcc2rs::LazyStatic::get(&raw mut waiting_13));
        libc::pthread_mutex_unlock(
            (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_11)) as *mut ::libc::pthread_mutex_t),
        );
        if (w != 0) {
            break;
        }
        libcc2rs::cancellable(|| unsafe { libc::usleep((500_u32)) });
    }
    libcc2rs::c_pthread_cancel_unsafe((t));
    libcc2rs::cancellable(|| unsafe {
        libc::pthread_join((t), (&mut r as *mut *mut ::libc::c_void))
    });
    show_18((c"wait".as_ptr().cast_mut()).cast_const(), r);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::pthread_mutex_trylock(
            (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_11)) as *mut ::libc::pthread_mutex_t),
        )),
    );
    libcc2rs::c_pthread_create_unsafe(
        (&mut t as *mut u64),
        (std::ptr::null()),
        (Some(spinner_17 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void)),
        (0 as *mut ::libc::c_void),
    );
    libcc2rs::c_pthread_cancel_unsafe((t));
    libcc2rs::cancellable(|| unsafe { libc::usleep((3000_u32)) });
    ::libcc2rs::volatile_store_unsafe(&mut (*libcc2rs::LazyStatic::get(&raw mut stop_16)), 1);
    libcc2rs::cancellable(|| unsafe {
        libc::pthread_join((t), (&mut r as *mut *mut ::libc::c_void))
    });
    show_18((c"disabled".as_ptr().cast_mut()).cast_const(), r);
    libcc2rs::set_signal_handler_unsafe((10), (Some(h_21 as unsafe fn(i32))));
    libcc2rs::c_pthread_create_unsafe(
        (&mut t as *mut u64),
        (std::ptr::null()),
        (Some(sleeper_22 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void)),
        (0 as *mut ::libc::c_void),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (pthread_kill_foreign(t, 0)),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (pthread_kill_foreign(t, 10)),
    );
    libcc2rs::cancellable(|| unsafe {
        libc::pthread_join((t), (&mut r as *mut *mut ::libc::c_void))
    });
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((::libcc2rs::volatile_load_unsafe(
            &mut (*libcc2rs::LazyStatic::get(&raw mut handled_19)),
        )) == (10)) as i32),
        (((libc::pthread_equal((*libcc2rs::LazyStatic::get(&raw mut handled_by_20)), (t))) != (0))
            as i32),
    );
    return 0;
}
::libcc2rs::foreign_function_unsafe!(pthread_kill_foreign = pthread_kill(a0: u64 , a1: i32 , ) -> i32 );
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut order_2);
    libcc2rs::LazyStatic::get(&raw mut used_3);
    libcc2rs::LazyStatic::get(&raw mut one_5);
    libcc2rs::LazyStatic::get(&raw mut two_6);
    libcc2rs::LazyStatic::get(&raw mut three_7);
    libcc2rs::LazyStatic::get(&raw mut fds_8);
    libcc2rs::LazyStatic::get(&raw mut m_11);
    libcc2rs::LazyStatic::get(&raw mut cv_12);
    libcc2rs::LazyStatic::get(&raw mut waiting_13);
    libcc2rs::LazyStatic::get(&raw mut stop_16);
    libcc2rs::LazyStatic::get(&raw mut handled_19);
    libcc2rs::LazyStatic::get(&raw mut handled_by_20);
}
