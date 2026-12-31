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
pub struct __pthread_rwlock_arch_t {
    pub __readers: u32,
    pub __writers: u32,
    pub __wrphase_futex: u32,
    pub __writers_futex: u32,
    pub __pad3: u32,
    pub __pad4: u32,
    pub __cur_writer: i32,
    pub __shared: i32,
    pub __rwelision: i8,
    pub __pad1: [u8; 7],
    pub __pad2: u64,
    pub __flags: u32,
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
pub static mut m_1: libcc2rs::LazyStatic<::libc::pthread_mutex_t> =
    libcc2rs::LazyStatic::new(|| unsafe { std::mem::zeroed() });
pub static mut c_2: libcc2rs::LazyStatic<::libc::pthread_cond_t> =
    libcc2rs::LazyStatic::new(|| unsafe { std::mem::zeroed() });
pub static mut once_3: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0 });
pub static mut key_4: libcc2rs::LazyStatic<u32> = libcc2rs::LazyStatic::new(|| unsafe { 0_u32 });
pub static mut rw_5: libcc2rs::LazyStatic<::libc::pthread_rwlock_t> =
    libcc2rs::LazyStatic::new(|| unsafe { std::mem::zeroed() });
pub static mut queue_6: libcc2rs::LazyStatic<[i32; 4]> =
    libcc2rs::LazyStatic::new(|| unsafe { [0_i32; 4] });
pub static mut head_7: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub static mut tail_8: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub static mut done_9: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub static mut mine_10: libcc2rs::LazyThreadLocal<i32> =
    libcc2rs::LazyThreadLocal::new(|| unsafe { 5 });
pub static mut sem_11: libcc2rs::LazyStatic<::libc::sem_t> =
    libcc2rs::LazyStatic::new(|| unsafe { std::mem::zeroed() });
pub static mut bar_12: libcc2rs::LazyStatic<::libc::pthread_barrier_t> =
    libcc2rs::LazyStatic::new(|| unsafe { std::mem::zeroed() });
pub static mut inits_13: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub unsafe fn init_14() {
    (*libcc2rs::LazyStatic::get(&raw mut inits_13)).postfix_inc();
}
pub unsafe fn del_15(mut p: *mut ::libc::c_void) {
    libc::pthread_mutex_lock(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_1)) as *mut ::libc::pthread_mutex_t),
    );
    libc::printf(
        (c"del %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*(p as *mut i32)),
    );
    libc::pthread_mutex_unlock(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_1)) as *mut ::libc::pthread_mutex_t),
    );
    c_free((p));
}
pub unsafe fn producer_16(mut p: *mut ::libc::c_void) -> *mut ::libc::c_void {
    libc::pthread_once(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut once_3)) as *mut i32),
        std::mem::transmute((Some(init_14 as unsafe fn()))),
    );
    {
        let mut i: i32 = 1;
        'loop_: while ((i) <= (20)) {
            'for_body: {
                libc::pthread_mutex_lock(
                    (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_1))
                        as *mut ::libc::pthread_mutex_t),
                );
                'loop_: while (((*libcc2rs::LazyStatic::get(&raw mut tail_8))
                    - (*libcc2rs::LazyStatic::get(&raw mut head_7)))
                    == (4))
                {
                    libc::pthread_cond_wait(
                        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut c_2))
                            as *mut ::libc::pthread_cond_t),
                        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_1))
                            as *mut ::libc::pthread_mutex_t),
                    );
                }
                (*libcc2rs::LazyStatic::get(&raw mut queue_6))[(((*libcc2rs::LazyStatic::get(
                    &raw mut tail_8,
                ))
                .postfix_inc())
                    % (4))
                    as usize] = i;
                libc::pthread_cond_broadcast(
                    (&raw mut (*libcc2rs::LazyStatic::get(&raw mut c_2))
                        as *mut ::libc::pthread_cond_t),
                );
                libc::pthread_mutex_unlock(
                    (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_1))
                        as *mut ::libc::pthread_mutex_t),
                );
            }
            i.postfix_inc();
        }
    }
    return (0 as *mut ::libc::c_void);
}
pub unsafe fn consumer_17(mut p: *mut ::libc::c_void) -> *mut ::libc::c_void {
    let mut sum: i64 = 0_i64;
    libc::pthread_once(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut once_3)) as *mut i32),
        std::mem::transmute((Some(init_14 as unsafe fn()))),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (20)) {
            'for_body: {
                libc::pthread_mutex_lock(
                    (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_1))
                        as *mut ::libc::pthread_mutex_t),
                );
                'loop_: while ((*libcc2rs::LazyStatic::get(&raw mut tail_8))
                    == (*libcc2rs::LazyStatic::get(&raw mut head_7)))
                {
                    libc::pthread_cond_wait(
                        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut c_2))
                            as *mut ::libc::pthread_cond_t),
                        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_1))
                            as *mut ::libc::pthread_mutex_t),
                    );
                }
                sum += ((*libcc2rs::LazyStatic::get(&raw mut queue_6))
                    [(((*libcc2rs::LazyStatic::get(&raw mut head_7)).postfix_inc()) % (4)) as usize]
                    as i64);
                libc::pthread_cond_broadcast(
                    (&raw mut (*libcc2rs::LazyStatic::get(&raw mut c_2))
                        as *mut ::libc::pthread_cond_t),
                );
                libc::pthread_mutex_unlock(
                    (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_1))
                        as *mut ::libc::pthread_mutex_t),
                );
            }
            i.postfix_inc();
        }
    }
    let mut k: *mut i32 = (c_malloc((::std::mem::size_of::<i32>())) as *mut i32);
    (*k) = 77;
    libc::pthread_setspecific(
        (*libcc2rs::LazyStatic::get(&raw mut key_4)),
        (k as *const ::libc::c_void),
    );
    (*libcc2rs::LazyThreadLocal::get(&raw mut mine_10)).postfix_inc();
    libcc2rs::c_pthread_exit_unsafe(
        (((sum) + ((*libcc2rs::LazyThreadLocal::get(&raw mut mine_10)) as i64))
            as *mut ::libc::c_void),
    );
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn bw_18(mut p: *mut ::libc::c_void) -> *mut ::libc::c_void {
    let mut r: *mut i32 = (p as *mut i32);
    libc::pthread_rwlock_wrlock(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut rw_5)) as *mut ::libc::pthread_rwlock_t),
    );
    (*libcc2rs::LazyStatic::get(&raw mut n_19)).postfix_inc();
    libc::pthread_rwlock_unlock(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut rw_5)) as *mut ::libc::pthread_rwlock_t),
    );
    (*r) = (((libc::pthread_barrier_wait(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut bar_12)) as *mut ::libc::pthread_barrier_t),
    )) == (-1_i32)) as i32);
    libc::pthread_rwlock_rdlock(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut rw_5)) as *mut ::libc::pthread_rwlock_t),
    );
    let mut v: i32 = (*libcc2rs::LazyStatic::get(&raw mut n_19));
    libc::pthread_rwlock_unlock(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut rw_5)) as *mut ::libc::pthread_rwlock_t),
    );
    libc::sem_post((&raw mut (*libcc2rs::LazyStatic::get(&raw mut sem_11)) as *mut ::libc::sem_t));
    return ((v as i64) as *mut ::libc::c_void);
}
static mut n_19: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut p: u64 = 0_u64;
    let mut q: u64 = 0_u64;
    let mut r: *mut ::libc::c_void = std::ptr::null_mut();
    libc::pthread_key_create(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut key_4)) as *mut u32),
        std::mem::transmute::<
            Option<unsafe fn(*mut ::libc::c_void)>,
            Option<unsafe extern "C" fn(*mut ::libc::c_void)>,
        >((Some(del_15 as unsafe fn(*mut ::libc::c_void)))),
    );
    libcc2rs::c_pthread_create_unsafe(
        (&mut p as *mut u64),
        (std::ptr::null()),
        (Some(producer_16 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void)),
        (std::ptr::null_mut()),
    );
    libcc2rs::c_pthread_create_unsafe(
        (&mut q as *mut u64),
        (std::ptr::null()),
        (Some(consumer_17 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void)),
        (std::ptr::null_mut()),
    );
    libc::pthread_join((p), (&mut r as *mut *mut ::libc::c_void));
    let mut joined: i32 = (((r).is_null()) as i32);
    libc::pthread_join((q), (&mut r as *mut *mut ::libc::c_void));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (joined),
    );
    libc::printf(
        (c"%ld %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r as i64),
        (*libcc2rs::LazyThreadLocal::get(&raw mut mine_10)),
        (*libcc2rs::LazyStatic::get(&raw mut inits_13)),
    );
    let mut t: [u64; 3] = [0_u64; 3];
    let mut s: [i32; 3] = [0_i32; 3];
    libc::pthread_barrier_init(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut bar_12)) as *mut ::libc::pthread_barrier_t),
        (std::ptr::null()),
        (3_u32),
    );
    libc::sem_init(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut sem_11)) as *mut ::libc::sem_t),
        (0),
        (0_u32),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                libcc2rs::c_pthread_create_unsafe(
                    (&mut t[(i) as usize] as *mut u64),
                    (std::ptr::null()),
                    (Some(bw_18 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void)),
                    ((&mut s[(i) as usize] as *mut i32) as *mut ::libc::c_void),
                );
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                libc::sem_wait(
                    (&raw mut (*libcc2rs::LazyStatic::get(&raw mut sem_11)) as *mut ::libc::sem_t),
                );
            }
            i.postfix_inc();
        }
    }
    let mut serial: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                libc::pthread_join((t[(i) as usize]), (&mut r as *mut *mut ::libc::c_void));
                serial += s[(i) as usize];
                libc::printf(
                    (c"%ld ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (r as i64),
                );
            }
            i.postfix_inc();
        }
    }
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (serial),
    );
    let mut ts: ::libc::timespec = std::mem::zeroed();
    libc::clock_gettime((libc::CLOCK_REALTIME), (&mut ts as *mut ::libc::timespec));
    ts.tv_nsec += 20000000_i64;
    if ((ts.tv_nsec) >= (1000000000_i64)) {
        ts.tv_sec.postfix_inc();
        ts.tv_nsec -= 1000000000_i64;
    }
    libc::pthread_mutex_lock(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_1)) as *mut ::libc::pthread_mutex_t),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libc::pthread_cond_timedwait(
            (&raw mut (*libcc2rs::LazyStatic::get(&raw mut c_2)) as *mut ::libc::pthread_cond_t),
            (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_1)) as *mut ::libc::pthread_mutex_t),
            ((&mut ts as *mut ::libc::timespec).cast_const()),
        )) == (libc::ETIMEDOUT)) as i32),
    );
    libc::pthread_mutex_unlock(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_1)) as *mut ::libc::pthread_mutex_t),
    );
    let mut a: ::libc::pthread_mutexattr_t = std::mem::zeroed();
    libc::pthread_mutexattr_init((&mut a as *mut ::libc::pthread_mutexattr_t));
    libc::pthread_mutexattr_settype((&mut a as *mut ::libc::pthread_mutexattr_t), (1_i32));
    let mut rm: ::libc::pthread_mutex_t = std::mem::zeroed();
    libc::pthread_mutex_init(
        (&mut rm as *mut ::libc::pthread_mutex_t),
        ((&mut a as *mut ::libc::pthread_mutexattr_t).cast_const()),
    );
    libc::pthread_mutex_lock((&mut rm as *mut ::libc::pthread_mutex_t));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::pthread_mutex_trylock((&mut rm as *mut ::libc::pthread_mutex_t))),
    );
    libc::pthread_mutex_unlock((&mut rm as *mut ::libc::pthread_mutex_t));
    libc::pthread_mutex_unlock((&mut rm as *mut ::libc::pthread_mutex_t));
    libc::pthread_mutex_destroy((&mut rm as *mut ::libc::pthread_mutex_t));
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::sem_trywait(
            (&raw mut (*libcc2rs::LazyStatic::get(&raw mut sem_11)) as *mut ::libc::sem_t),
        )),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EAGAIN)) as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::pthread_equal((libc::pthread_self()), (libc::pthread_self()))),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut m_1);
    libcc2rs::LazyStatic::get(&raw mut c_2);
    libcc2rs::LazyStatic::get(&raw mut once_3);
    libcc2rs::LazyStatic::get(&raw mut key_4);
    libcc2rs::LazyStatic::get(&raw mut rw_5);
    libcc2rs::LazyStatic::get(&raw mut queue_6);
    libcc2rs::LazyStatic::get(&raw mut head_7);
    libcc2rs::LazyStatic::get(&raw mut tail_8);
    libcc2rs::LazyStatic::get(&raw mut done_9);
    libcc2rs::LazyStatic::get(&raw mut sem_11);
    libcc2rs::LazyStatic::get(&raw mut bar_12);
    libcc2rs::LazyStatic::get(&raw mut inits_13);
}
