extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct sched_param {
    #[offset(0)]
    pub sched_priority: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(128)]
pub struct cpu_set_t {
    #[offset(0)]
    #[byte_size(128)]
    #[array_len(16)]
    pub __bits: Box<[u64]>,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct __pthread_internal_list {
    #[offset(0)]
    #[byte_size(8)]
    pub __prev: Ptr<__pthread_internal_list>,
    #[offset(8)]
    #[byte_size(8)]
    pub __next: Ptr<__pthread_internal_list>,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(40)]
pub struct __pthread_mutex_s {
    #[offset(0)]
    pub __lock: i32,
    #[offset(4)]
    pub __count: u32,
    #[offset(8)]
    pub __owner: i32,
    #[offset(12)]
    pub __nusers: u32,
    #[offset(16)]
    pub __kind: i32,
    #[offset(20)]
    pub __spins: i16,
    #[offset(22)]
    pub __elision: i16,
    #[offset(24)]
    #[byte_size(16)]
    pub __list: __pthread_internal_list,
}
pub fn pthread_getschedparam_0(
    mut thread: u64,
    mut policy: Ptr<i32>,
    mut param: Ptr<sched_param>,
) -> i32 {
    return {
        let mut __tmp_0 = { field_ptr!(param, sched_priority) };
        let (mut __policy, mut __priority) = ((policy).read(), (__tmp_0).read());
        let __result = libcc2rs::with_native_thread(thread, |__thread| {
            libcc2rs::schedule_thread(__thread, (0) != 0, &mut __policy, &mut __priority)
        });
        (policy).write(__policy);
        (__tmp_0).write(__priority);
        __result
    };
}
pub fn pthread_setschedparam_1(mut thread: u64, policy: i32, mut param: Ptr<sched_param>) -> i32 {
    let policy: Value<i32> = Rc::new(RefCell::new(policy));
    let priority: Value<i32> = Rc::new(RefCell::new(field!(param, sched_priority).read()));
    return {
        let mut __tmp_1 = { policy.as_pointer() };
        let mut __tmp_2 = { priority.as_pointer() };
        let (mut __policy, mut __priority) = ((__tmp_1).read(), (__tmp_2).read());
        let __result = libcc2rs::with_native_thread(thread, |__thread| {
            libcc2rs::schedule_thread(__thread, (1) != 0, &mut __policy, &mut __priority)
        });
        (__tmp_1).write(__policy);
        (__tmp_2).write(__priority);
        __result
    };
}
pub fn pthread_attr_getschedparam_2(
    mut attr: Ptr<PthreadAttr>,
    mut param: Ptr<sched_param>,
) -> i32 {
    return libcc2rs::c_pthread_attr_priority(
        attr.reinterpret_cast::<PthreadAttr>(),
        (0) != 0,
        field_ptr!(param, sched_priority),
    );
}
pub fn pthread_attr_setschedparam_3(
    mut attr: Ptr<PthreadAttr>,
    mut param: Ptr<sched_param>,
) -> i32 {
    let priority: Value<i32> = Rc::new(RefCell::new(field!(param, sched_priority).read()));
    return libcc2rs::c_pthread_attr_priority((attr).clone(), (1) != 0, priority.as_pointer());
}
pub fn pthread_getaffinity_np_4(mut thread: u64, mut size: usize, mut cpus: Ptr<cpu_set_t>) -> i32 {
    return ((cpus).to_any())
        .reinterpret_cast::<u8>()
        .with_slice_mut(size, |__set| {
            libcc2rs::with_native_thread(thread, |__thread| {
                libcc2rs::bind_thread(__thread, (0) != 0, __set)
            })
        });
}
pub fn pthread_setaffinity_np_5(mut thread: u64, mut size: usize, mut cpus: Ptr<cpu_set_t>) -> i32 {
    return ((cpus).to_any())
        .reinterpret_cast::<u8>()
        .with_slice_mut(size, |__set| {
            libcc2rs::with_native_thread(thread, |__thread| {
                libcc2rs::bind_thread(__thread, (1) != 0, __set)
            })
        });
}
libcc2rs::shared_static!(
    pub static robust_6: Value<PthreadMutex> = Rc::new(RefCell::new(Default::default()));
);
libcc2rs::shared_static!(
    pub static go_7: Value<Semaphore> = Rc::new(RefCell::new(Default::default()));
);
pub fn die_8(mut a: AnyPtr) -> AnyPtr {
    libcc2rs::c_pthread_mutex_lock(robust_6.with(|v| v.as_pointer()));
    return a;
}
pub fn wait_go_9(mut a: AnyPtr) -> AnyPtr {
    libcc2rs::c_sem_wait(go_7.with(|v| v.as_pointer()));
    return a;
}
pub fn after_10(mut c: i32, mut ms: i64) -> libcc2rs::Timespec {
    let t: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_3 = { t.as_pointer() };
        match nix::time::clock_gettime(nix::time::ClockId::from_raw(c)) {
            Ok(__ts) => {
                (__tmp_3).with_mut(|__t| {
                    __t.tv_sec = __ts.tv_sec() as i64;
                    __t.tv_nsec = __ts.tv_nsec() as i64;
                });
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    (*t.borrow_mut()).tv_nsec += ms * 1000000_i64;
    (*t.borrow_mut()).tv_sec = {
        (({ (*t.borrow()).tv_sec } as i64) + ({ (*t.borrow()).tv_nsec } / 1000000000_i64))
            as ::libc::time_t
    };
    (*t.borrow_mut()).tv_nsec %= 1000000000_i64;
    return (*t.borrow()).clone();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<PthreadAttr> = Rc::new(RefCell::new(Default::default()));
    let i: Value<i32> = Rc::new(RefCell::new(0_i32));
    let j: Value<i32> = Rc::new(RefCell::new(0_i32));
    let n: Value<usize> = Rc::new(RefCell::new(0_usize));
    let p: Value<AnyPtr> = Rc::new(RefCell::new(AnyPtr::default()));
    let s: Value<sched_param> = Rc::new(RefCell::new(sched_param { sched_priority: 0 }));
    {
        (a.as_pointer()).write(Default::default());
        0
    };
    libcc2rs::c_pthread_attr_getdetachstate(a.as_pointer(), i.as_pointer());
    printf!(b"%d", ((*i.borrow()) == (0_i32)) as i32);
    libcc2rs::c_pthread_attr_getguardsize(a.as_pointer(), n.as_pointer());
    printf!(b" %zu", *n.borrow());
    libcc2rs::c_pthread_attr_setguardsize(a.as_pointer(), 0_usize);
    libcc2rs::c_pthread_attr_getguardsize(a.as_pointer(), n.as_pointer());
    printf!(b" %zu", *n.borrow());
    libcc2rs::c_pthread_attr_getschedpolicy(a.as_pointer(), i.as_pointer());
    printf!(
        b" %d %d",
        { ((*i.borrow()) == 0) as i32 },
        (libcc2rs::c_pthread_attr_setschedpolicy(a.as_pointer(), 77) == libc::EINVAL) as i32
    );
    libcc2rs::c_pthread_attr_setschedpolicy(a.as_pointer(), 1);
    libcc2rs::c_pthread_attr_getschedpolicy(a.as_pointer(), i.as_pointer());
    printf!(b" %d", ((*i.borrow()) == 1) as i32);
    (*s.borrow_mut()).sched_priority = 200;
    printf!(
        b" %d",
        (({ pthread_attr_setschedparam_3(a.as_pointer(), s.as_pointer(),) }) == libc::EINVAL)
            as i32
    );
    (*s.borrow_mut()).sched_priority = 20;
    {
        pthread_attr_setschedparam_3(a.as_pointer(), s.as_pointer())
    };
    (*s.borrow_mut()).sched_priority = 0;
    {
        pthread_attr_getschedparam_2(a.as_pointer(), s.as_pointer())
    };
    printf!(b" %d", { (*s.borrow()).sched_priority });
    libcc2rs::c_pthread_attr_getinheritsched(a.as_pointer(), i.as_pointer());
    printf!(b" %d", *i.borrow());
    libcc2rs::c_pthread_attr_setinheritsched(a.as_pointer(), 1_i32);
    libcc2rs::c_pthread_attr_getinheritsched(a.as_pointer(), i.as_pointer());
    printf!(b" %d", ((*i.borrow()) == (1_i32)) as i32);
    libcc2rs::c_pthread_attr_getscope(a.as_pointer(), i.as_pointer());
    printf!(
        b" %d %d",
        { *i.borrow() },
        (libcc2rs::c_pthread_attr_setscope(a.as_pointer(), 1_i32) == libc::ENOTSUP) as i32
    );
    libcc2rs::c_pthread_attr_setstack(
        a.as_pointer(),
        (stack_11.with(|v| v.decay())).to_any(),
        ::std::mem::size_of::<[i8; 131072]>(),
    );
    libcc2rs::c_pthread_attr_getstack(a.as_pointer(), p.as_pointer(), n.as_pointer());
    printf!(
        b" %d %zu\n",
        ({ (*p.borrow()).clone() } == { (stack_11.with(|v| v.decay())).to_any() }) as i32,
        *n.borrow()
    );
    0;
    let m: Value<PthreadMutexAttr> = Rc::new(RefCell::new(Default::default()));
    {
        (m.as_pointer()).write(Default::default());
        0
    };
    libcc2rs::c_pthread_mutexattr_gettype(m.as_pointer(), i.as_pointer());
    printf!(b"%d", ((*i.borrow()) == (0_i32)) as i32);
    printf!(
        b" %d",
        (libcc2rs::c_pthread_mutexattr_settype(m.as_pointer(), 9) == libc::EINVAL) as i32
    );
    libcc2rs::c_pthread_mutexattr_settype(m.as_pointer(), 1_i32);
    libcc2rs::c_pthread_mutexattr_gettype(m.as_pointer(), i.as_pointer());
    printf!(b" %d", ((*i.borrow()) == (1_i32)) as i32);
    libcc2rs::c_pthread_mutexattr_setpshared(m.as_pointer(), 1_i32);
    libcc2rs::c_pthread_mutexattr_getpshared(m.as_pointer(), i.as_pointer());
    printf!(b" %d", *i.borrow());
    libcc2rs::c_pthread_mutexattr_setprotocol(m.as_pointer(), 1_i32);
    libcc2rs::c_pthread_mutexattr_getprotocol(m.as_pointer(), i.as_pointer());
    printf!(b" %d", *i.borrow());
    libcc2rs::c_pthread_mutexattr_getprioceiling(m.as_pointer(), i.as_pointer());
    libcc2rs::c_pthread_mutexattr_setprioceiling(m.as_pointer(), 50);
    libcc2rs::c_pthread_mutexattr_getprioceiling(m.as_pointer(), j.as_pointer());
    printf!(
        b" %d %d %d",
        { *i.borrow() },
        { *j.borrow() },
        (libcc2rs::c_pthread_mutexattr_setprioceiling(m.as_pointer(), 0) == libc::EINVAL) as i32
    );
    libcc2rs::c_pthread_mutexattr_getrobust(m.as_pointer(), i.as_pointer());
    libcc2rs::c_pthread_mutexattr_setrobust(m.as_pointer(), 1_i32);
    libcc2rs::c_pthread_mutexattr_getrobust(m.as_pointer(), j.as_pointer());
    printf!(b" %d %d", *i.borrow(), *j.borrow());
    libcc2rs::c_pthread_mutexattr_gettype(m.as_pointer(), i.as_pointer());
    printf!(b" %d\n", *i.borrow());
    {
        (m.as_pointer()).write(Default::default());
        0
    };
    libcc2rs::c_pthread_mutexattr_setrobust(m.as_pointer(), 1_i32);
    libcc2rs::c_pthread_mutex_init(robust_6.with(|v| v.as_pointer()), m.as_pointer());
    let t: Value<u64> = Rc::new(RefCell::new(0_u64));
    libcc2rs::c_pthread_create(
        t.as_pointer(),
        Ptr::<PthreadAttr>::null(),
        FnPtr::<fn(AnyPtr) -> AnyPtr>::new(die_8),
        AnyPtr::default(),
    );
    libcc2rs::c_pthread_join({ *t.borrow() }, Ptr::<AnyPtr>::null());
    printf!(
        b"%d",
        (libcc2rs::c_pthread_mutex_lock(robust_6.with(|v| v.as_pointer())) == libc::EOWNERDEAD)
            as i32
    );
    printf!(
        b" %d %d",
        libcc2rs::c_pthread_mutex_consistent(robust_6.with(|v| v.as_pointer())),
        libcc2rs::c_pthread_mutex_unlock(robust_6.with(|v| v.as_pointer()))
    );
    printf!(
        b" %d",
        libcc2rs::c_pthread_mutex_lock(robust_6.with(|v| v.as_pointer()))
    );
    libcc2rs::c_pthread_mutex_unlock(robust_6.with(|v| v.as_pointer()));
    libcc2rs::c_pthread_create(
        t.as_pointer(),
        Ptr::<PthreadAttr>::null(),
        FnPtr::<fn(AnyPtr) -> AnyPtr>::new(die_8),
        AnyPtr::default(),
    );
    libcc2rs::c_pthread_join({ *t.borrow() }, Ptr::<AnyPtr>::null());
    printf!(
        b" %d",
        (libcc2rs::c_pthread_mutex_trylock(robust_6.with(|v| v.as_pointer())) == libc::EOWNERDEAD)
            as i32
    );
    printf!(
        b" %d",
        libcc2rs::c_pthread_mutex_unlock(robust_6.with(|v| v.as_pointer()))
    );
    printf!(
        b" %d",
        (libcc2rs::c_pthread_mutex_lock(robust_6.with(|v| v.as_pointer())) == libc::ENOTRECOVERABLE)
            as i32
    );
    printf!(
        b" %d\n",
        libcc2rs::c_pthread_mutex_destroy(robust_6.with(|v| v.as_pointer()))
    );
    let rec: Value<PthreadMutex> = Rc::new(RefCell::new(libcc2rs::mutex_of_kind(1)));
    printf!(
        b"%d %d",
        libcc2rs::c_pthread_mutex_lock(rec.as_pointer()),
        libcc2rs::c_pthread_mutex_lock(rec.as_pointer())
    );
    libcc2rs::c_pthread_mutex_unlock(rec.as_pointer());
    libcc2rs::c_pthread_mutex_unlock(rec.as_pointer());
    printf!(
        b" %d\n",
        (libcc2rs::c_pthread_mutex_getprioceiling(rec.as_pointer(), i.as_pointer()) == libc::EINVAL)
            as i32
    );
    let r: Value<PthreadRwLockAttr> = Rc::new(RefCell::new(Default::default()));
    libcc2rs::c_pthread_rwlockattr_init(r.as_pointer());
    libcc2rs::c_pthread_rwlockattr_getkind_np(r.as_pointer(), i.as_pointer());
    libcc2rs::c_pthread_rwlockattr_setkind_np(r.as_pointer(), 2_i32);
    libcc2rs::c_pthread_rwlockattr_getkind_np(r.as_pointer(), j.as_pointer());
    printf!(b"%d %d", *i.borrow(), *j.borrow());
    libcc2rs::c_pthread_rwlockattr_setpshared(r.as_pointer(), 1);
    libcc2rs::c_pthread_rwlockattr_getpshared(r.as_pointer(), i.as_pointer());
    printf!(b" %d", *i.borrow());
    let l: Value<PthreadRwLock> = Rc::new(RefCell::new(Default::default()));
    libcc2rs::c_pthread_rwlock_init(l.as_pointer());
    libcc2rs::c_pthread_rwlockattr_destroy(r.as_pointer());
    let w: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    libcc2rs::c_pthread_rwlock_rdlock(l.as_pointer());
    let __rhs = { after_10(libc::CLOCK_MONOTONIC, 20_i64) };
    (*w.borrow_mut()) = __rhs;
    printf!(
        b" %d",
        (libcc2rs::c_pthread_rwlock_clockwrlock(
            l.as_pointer(),
            libc::CLOCK_MONOTONIC,
            w.as_pointer()
        ) == libc::ETIMEDOUT) as i32
    );
    printf!(
        b" %d\n",
        libcc2rs::c_pthread_rwlock_clockrdlock(
            l.as_pointer(),
            libc::CLOCK_MONOTONIC,
            w.as_pointer()
        )
    );
    libcc2rs::c_pthread_rwlock_unlock(l.as_pointer());
    libcc2rs::c_pthread_rwlock_unlock(l.as_pointer());
    0;
    let c: Value<PthreadCondAttr> = Rc::new(RefCell::new(Default::default()));
    {
        (c.as_pointer()).write(Default::default());
        0
    };
    libcc2rs::c_pthread_condattr_getclock(c.as_pointer(), i.as_pointer());
    libcc2rs::c_pthread_condattr_setpshared(c.as_pointer(), 1);
    libcc2rs::c_pthread_condattr_setclock(c.as_pointer(), libc::CLOCK_MONOTONIC);
    libcc2rs::c_pthread_condattr_getclock(c.as_pointer(), j.as_pointer());
    printf!(b"%d %d", *i.borrow(), *j.borrow());
    libcc2rs::c_pthread_condattr_getpshared(c.as_pointer(), i.as_pointer());
    printf!(b" %d", *i.borrow());
    let v: Value<PthreadCond> = Rc::new(RefCell::new(Default::default()));
    libcc2rs::c_pthread_cond_init(v.as_pointer(), c.as_pointer());
    let q: Value<PthreadMutex> = Rc::new(RefCell::new(Default::default()));
    libcc2rs::c_pthread_mutex_lock(q.as_pointer());
    let __rhs = { after_10(libc::CLOCK_MONOTONIC, 20_i64) };
    (*w.borrow_mut()) = __rhs;
    printf!(
        b" %d\n",
        (libcc2rs::c_pthread_cond_timedwait(v.as_pointer(), q.as_pointer(), w.as_pointer())
            == libc::ETIMEDOUT) as i32
    );
    let b: Value<PthreadBarrierAttr> = Rc::new(RefCell::new(Default::default()));
    libcc2rs::c_pthread_barrierattr_init(b.as_pointer());
    libcc2rs::c_pthread_barrierattr_setpshared(b.as_pointer(), 1);
    libcc2rs::c_pthread_barrierattr_getpshared(b.as_pointer(), i.as_pointer());
    printf!(b"%d\n", *i.borrow());
    libcc2rs::c_pthread_barrierattr_destroy(b.as_pointer());
    libcc2rs::c_sem_init(go_7.with(|v| v.as_pointer()), 0_u32);
    let __rhs = { after_10(libc::CLOCK_MONOTONIC, 20_i64) };
    (*w.borrow_mut()) = __rhs;
    printf!(
        b"%d",
        libcc2rs::c_sem_clockwait(
            go_7.with(|v| v.as_pointer()),
            libc::CLOCK_MONOTONIC,
            w.as_pointer()
        )
    );
    printf!(
        b" %d",
        ((libcc2rs::cpp2rust_errno().read()) == libc::ETIMEDOUT) as i32
    );
    libcc2rs::c_pthread_create(
        t.as_pointer(),
        Ptr::<PthreadAttr>::null(),
        FnPtr::<fn(AnyPtr) -> AnyPtr>::new(wait_go_9),
        (go_7.with(|v| v.as_pointer())).to_any(),
    );
    printf!(
        b" %d",
        (libcc2rs::c_pthread_tryjoin_np({ *t.borrow() }, p.as_pointer()) == libc::EBUSY) as i32
    );
    let __rhs = { after_10(libc::CLOCK_REALTIME, 20_i64) };
    (*w.borrow_mut()) = __rhs;
    printf!(
        b" %d",
        (libcc2rs::c_pthread_timedjoin_np({ *t.borrow() }, p.as_pointer(), w.as_pointer())
            == libc::ETIMEDOUT) as i32
    );
    libcc2rs::c_sem_post(go_7.with(|v| v.as_pointer()));
    let __rhs = { after_10(libc::CLOCK_MONOTONIC, 5000_i64) };
    (*w.borrow_mut()) = __rhs;
    printf!(
        b" %d",
        libcc2rs::c_pthread_clockjoin_np(
            { *t.borrow() },
            p.as_pointer(),
            libc::CLOCK_MONOTONIC,
            w.as_pointer()
        )
    );
    printf!(
        b" %d\n",
        ({ (*p.borrow()).clone() } == { (go_7.with(|v| v.as_pointer())).to_any() }) as i32
    );
    printf!(
        b"%d %d",
        libcc2rs::c_pthread_setconcurrency(3),
        libcc2rs::c_pthread_getconcurrency()
    );
    {
        pthread_getschedparam_0(libcc2rs::thread_id(), i.as_pointer(), s.as_pointer())
    };
    printf!(b" %d %d", ((*i.borrow()) == 0) as i32, {
        (*s.borrow()).sched_priority
    });
    (*s.borrow_mut()).sched_priority = 0;
    printf!(
        b" %d %d",
        { pthread_setschedparam_1(libcc2rs::thread_id(), 0, s.as_pointer(),) },
        (({ pthread_setschedparam_1(libcc2rs::thread_id(), 99, s.as_pointer(),) }) == libc::EINVAL)
            as i32
    );
    printf!(
        b" %d",
        libcc2rs::c_pthread_setschedprio(libcc2rs::thread_id(), 0)
    );
    let cpus: Value<cpu_set_t> = <Value<cpu_set_t>>::default();
    let one: Value<cpu_set_t> = <Value<cpu_set_t>>::default();
    {
        pthread_getaffinity_np_4(libcc2rs::thread_id(), 128usize, cpus.as_pointer())
    };
    printf!(
        b" %d",
        (({ __sched_cpucount_foreign(128usize, cpus.as_pointer(),) }) > 0) as i32
    );
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        {
            let mut __tmp_4 = { (one.as_pointer()).to_any() };
            (__tmp_4).memset(('\0' as i32) as u8, 128usize);
            (__tmp_4).clone()
        };
    }
    (*i.borrow_mut()) = 0;
    'loop_: while !(({
        let mut __cpu: usize = (*i.borrow()) as usize;
        if (__cpu).wrapping_div(8_usize) < (128usize) {
            (((elem!(
                (array_field_ptr!(cpus.as_pointer(), __bits)).reinterpret_cast::<u64>(),
                ((__cpu) as u64).wrapping_div(
                    ((8_usize).wrapping_mul(::std::mem::size_of::<u64>() as usize)) as u64
                )
            )
            .read())
                & ((1 as u64)
                    << (((__cpu) as u64).wrapping_rem(
                        ((8_usize).wrapping_mul(::std::mem::size_of::<u64>() as usize)) as u64,
                    ))))
                != 0_u64) as i32
        } else {
            0
        }
    }) != 0)
    {
        'for_body: {}
        (*i.borrow_mut()).prefix_inc();
    }
    ({
        let mut __cpu: usize = (*i.borrow()) as usize;
        if (__cpu).wrapping_div(8_usize) < (128usize) {
            {
                elem!(
                    (array_field_ptr!(one.as_pointer(), __bits)).reinterpret_cast::<u64>(),
                    ((__cpu) as u64).wrapping_div(
                        ((8_usize).wrapping_mul(::std::mem::size_of::<u64>() as usize)) as u64
                    )
                )
                .with_mut(|__v| {
                    *__v = *__v
                        | ((1 as u64)
                            << (((__cpu) as u64).wrapping_rem(
                                ((8_usize).wrapping_mul(::std::mem::size_of::<u64>() as usize))
                                    as u64,
                            )))
                })
            };
        } else {
        }
    });
    printf!(b" %d", {
        pthread_setaffinity_np_5(libcc2rs::thread_id(), 128usize, one.as_pointer())
    });
    {
        pthread_getaffinity_np_4(libcc2rs::thread_id(), 128usize, cpus.as_pointer())
    };
    printf!(
        b" %d %d",
        { __sched_cpucount_foreign(128usize, cpus.as_pointer(),) },
        (((cpus.as_pointer()).to_any()).memcmp(&((one.as_pointer()).to_any()), 128usize) == 0)
            as i32
    );
    let k: Value<i32> = Rc::new(RefCell::new(0_i32));
    printf!(
        b" %d",
        libcc2rs::c_pthread_getcpuclockid(libcc2rs::thread_id(), k.as_pointer())
    );
    let z: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    printf!(b" %d\n", {
        let mut __tmp_5 = { z.as_pointer() };
        match nix::time::clock_gettime(nix::time::ClockId::from_raw({ *k.borrow() })) {
            Ok(__ts) => {
                (__tmp_5).with_mut(|__t| {
                    __t.tv_sec = __ts.tv_sec() as i64;
                    __t.tv_nsec = __ts.tv_nsec() as i64;
                });
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    });
    libcc2rs::c_pthread_getattr_default_np(a.as_pointer());
    libcc2rs::c_pthread_attr_setstacksize(a.as_pointer(), (1 << 20) as usize);
    libcc2rs::c_pthread_setattr_default_np(a.as_pointer());
    libcc2rs::c_pthread_getattr_default_np(a.as_pointer());
    libcc2rs::c_pthread_attr_getstacksize(a.as_pointer(), n.as_pointer());
    printf!(b"%zu\n", *n.borrow());
    return 0;
}
libcc2rs::shared_static!(
    static stack_11: Value<Box<[i8]>> = Rc::new(RefCell::new(
        (0..131072).map(|_| 0_i8).collect::<Box<[i8]>>(),
    ));
);
libcc2rs::foreign_struct!(sched_param);
libcc2rs::foreign_struct!(cpu_set_t);
::libcc2rs::foreign_function!(__sched_cpucount_foreign = __sched_cpucount(a0: usize , a1: Ptr< cpu_set_t > , ) -> i32 );
pub fn __cpp2rust_init_globals() {
    let _ = robust_6.with(|_| ());
    let _ = go_7.with(|_| ());
}
