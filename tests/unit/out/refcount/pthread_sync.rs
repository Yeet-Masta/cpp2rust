extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
libcc2rs::shared_static!(
    pub static m_0: Value<PthreadMutex> = Rc::new(RefCell::new(Default::default()));
);
libcc2rs::shared_static!(
    pub static c_1: Value<PthreadCond> = Rc::new(RefCell::new(Default::default()));
);
libcc2rs::shared_static!(
    pub static once_2: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::shared_static!(
    pub static key_3: Value<u32> = Rc::new(RefCell::new(0_u32));
);
libcc2rs::shared_static!(
    pub static rw_4: Value<PthreadRwLock> = Rc::new(RefCell::new(Default::default()));
);
libcc2rs::shared_static!(
    pub static queue_5: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..4).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
libcc2rs::shared_static!(
    pub static head_6: Value<i32> = Rc::new(RefCell::new(0_i32));
);
libcc2rs::shared_static!(
    pub static tail_7: Value<i32> = Rc::new(RefCell::new(0_i32));
);
libcc2rs::shared_static!(
    pub static done_8: Value<i32> = Rc::new(RefCell::new(0_i32));
);
libcc2rs::thread_static!(
    pub static mine_9: Value<i32> = Rc::new(RefCell::new(5));
);
libcc2rs::shared_static!(
    pub static sem_10: Value<Semaphore> = Rc::new(RefCell::new(Default::default()));
);
libcc2rs::shared_static!(
    pub static bar_11: Value<PthreadBarrier> = Rc::new(RefCell::new(Default::default()));
);
libcc2rs::shared_static!(
    pub static inits_12: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn init_13() {
    (*inits_12.with(Value::clone).borrow_mut()).postfix_inc();
}
pub fn del_14(mut p: AnyPtr) {
    libcc2rs::c_pthread_mutex_lock((m_0.with(|v| v.as_pointer())));
    printf!(b"del %d\n", (p.reinterpret_cast::<i32>().read()));
    libcc2rs::c_pthread_mutex_unlock((m_0.with(|v| v.as_pointer())));
    libcc2rs::c_free(((p).clone()));
}
pub fn producer_15(mut p: AnyPtr) -> AnyPtr {
    libcc2rs::c_pthread_once(
        (once_2.with(|v| v.as_pointer())),
        (FnPtr::<fn()>::new(init_13)),
    );
    {
        let mut i: i32 = 1;
        'loop_: while (i <= 20) {
            'for_body: {
                libcc2rs::c_pthread_mutex_lock((m_0.with(|v| v.as_pointer())));
                'loop_: while ((tail_7.with(|rc| *rc.borrow()) - head_6.with(|rc| *rc.borrow()))
                    == 4)
                {
                    libcc2rs::c_pthread_cond_wait(
                        (c_1.with(|v| v.as_pointer())),
                        (m_0.with(|v| v.as_pointer())),
                    );
                }
                (*queue_5.with(Value::clone).borrow_mut())
                    [((*tail_7.with(Value::clone).borrow_mut()).postfix_inc() % 4) as usize] = i;
                libcc2rs::c_pthread_cond_broadcast((c_1.with(|v| v.as_pointer())));
                libcc2rs::c_pthread_mutex_unlock((m_0.with(|v| v.as_pointer())));
            }
            i.postfix_inc();
        }
    }
    return (AnyPtr::default());
}
pub fn consumer_16(mut p: AnyPtr) -> AnyPtr {
    let mut sum: i64 = 0_i64;
    libcc2rs::c_pthread_once(
        (once_2.with(|v| v.as_pointer())),
        (FnPtr::<fn()>::new(init_13)),
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 20) {
            'for_body: {
                libcc2rs::c_pthread_mutex_lock((m_0.with(|v| v.as_pointer())));
                'loop_: while (tail_7.with(|rc| *rc.borrow()) == head_6.with(|rc| *rc.borrow())) {
                    libcc2rs::c_pthread_cond_wait(
                        (c_1.with(|v| v.as_pointer())),
                        (m_0.with(|v| v.as_pointer())),
                    );
                }
                sum += (({
                    let __idx0 =
                        ((*head_6.with(Value::clone).borrow_mut()).postfix_inc() % 4) as usize;
                    queue_5.with(|rc| rc.borrow()[__idx0])
                }) as i64);
                libcc2rs::c_pthread_cond_broadcast((c_1.with(|v| v.as_pointer())));
                libcc2rs::c_pthread_mutex_unlock((m_0.with(|v| v.as_pointer())));
            }
            i.postfix_inc();
        }
    }
    let mut k: Ptr<i32> =
        libcc2rs::c_malloc((::std::mem::size_of::<i32>())).reinterpret_cast::<i32>();
    k.write(77);
    libcc2rs::c_pthread_setspecific((key_3.with(|rc| *rc.borrow())), ((k).to_any()));
    (*mine_9.with(Value::clone).borrow_mut()).postfix_inc();
    libcc2rs::c_pthread_exit(
        (<AnyPtr>::from_int((sum + (mine_9.with(|rc| *rc.borrow()) as i64)) as usize)),
    );
    panic!("ub: non-void function does not return a value")
}
pub fn bw_17(mut p: AnyPtr) -> AnyPtr {
    let mut r: Ptr<i32> = p.reinterpret_cast::<i32>();
    libcc2rs::c_pthread_rwlock_wrlock((rw_4.with(|v| v.as_pointer())));
    (*n_18.with(Value::clone).borrow_mut()).postfix_inc();
    libcc2rs::c_pthread_rwlock_unlock((rw_4.with(|v| v.as_pointer())));
    let __rhs =
        ((libcc2rs::c_pthread_barrier_wait((bar_11.with(|v| v.as_pointer()))) == -1_i32) as i32);
    r.write(__rhs);
    libcc2rs::c_pthread_rwlock_rdlock((rw_4.with(|v| v.as_pointer())));
    let mut v: i32 = n_18.with(|rc| *rc.borrow());
    libcc2rs::c_pthread_rwlock_unlock((rw_4.with(|v| v.as_pointer())));
    libcc2rs::c_sem_post((sem_10.with(|v| v.as_pointer())));
    return <AnyPtr>::from_int((v as i64) as usize);
}
libcc2rs::shared_static!(
    static n_18: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let p: Value<u64> = Rc::new(RefCell::new(0_u64));
    let q: Value<u64> = Rc::new(RefCell::new(0_u64));
    let r: Value<AnyPtr> = Rc::new(RefCell::new(AnyPtr::default()));
    libcc2rs::c_pthread_key_create(
        (key_3.with(|v| v.as_pointer())),
        (FnPtr::<fn(AnyPtr)>::new(del_14)),
    );
    libcc2rs::c_pthread_create(
        (p.as_pointer()),
        (Ptr::<PthreadAttr>::null()),
        (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(producer_15)),
        (AnyPtr::default()),
    );
    libcc2rs::c_pthread_create(
        (q.as_pointer()),
        (Ptr::<PthreadAttr>::null()),
        (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(consumer_16)),
        (AnyPtr::default()),
    );
    libcc2rs::c_pthread_join(({ (*p.borrow()) }), (r.as_pointer()));
    let mut joined: i32 = (((*r.borrow()).is_null()) as i32);
    libcc2rs::c_pthread_join(({ (*q.borrow()) }), (r.as_pointer()));
    printf!(b"%d\n", joined);
    printf!(
        b"%ld %d %d\n",
        ((*r.borrow()).to_int() as i64),
        mine_9.with(|rc| *rc.borrow()),
        inits_12.with(|rc| *rc.borrow())
    );
    let t: Value<Box<[u64]>> = Rc::new(RefCell::new((0..3).map(|_| 0_u64).collect::<Box<[u64]>>()));
    let s: Value<Box<[i32]>> = Rc::new(RefCell::new((0..3).map(|_| 0_i32).collect::<Box<[i32]>>()));
    libcc2rs::c_pthread_barrier_init((bar_11.with(|v| v.as_pointer())), (3_u32));
    libcc2rs::c_sem_init((sem_10.with(|v| v.as_pointer())), (0_u32));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                libcc2rs::c_pthread_create(
                    (t.decay().offset(i)),
                    (Ptr::<PthreadAttr>::null()),
                    (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(bw_17)),
                    ((s.decay().offset(i)).to_any()),
                );
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                libcc2rs::c_sem_wait((sem_10.with(|v| v.as_pointer())));
            }
            i.postfix_inc();
        }
    }
    let mut serial: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                libcc2rs::c_pthread_join(({ (*t.borrow())[(i) as usize] }), (r.as_pointer()));
                serial += (*s.borrow())[(i) as usize];
                printf!(b"%ld ", ((*r.borrow()).to_int() as i64));
            }
            i.postfix_inc();
        }
    }
    printf!(b"%d\n", serial);
    let ts: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_0 = { (ts.as_pointer()) };
        match nix::time::clock_gettime(nix::time::ClockId::from_raw((libc::CLOCK_REALTIME))) {
            Ok(__ts) => {
                (__tmp_0).with_mut(|__t| {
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
    (*ts.borrow_mut()).tv_nsec += 20000000_i64;
    if ({ (*ts.borrow()).tv_nsec } >= 1000000000_i64) {
        (*ts.borrow_mut()).tv_sec.postfix_inc();
        (*ts.borrow_mut()).tv_nsec -= 1000000000_i64;
    }
    libcc2rs::c_pthread_mutex_lock((m_0.with(|v| v.as_pointer())));
    printf!(
        b"%d\n",
        ((libcc2rs::c_pthread_cond_timedwait(
            (c_1.with(|v| v.as_pointer())),
            (m_0.with(|v| v.as_pointer())),
            (ts.as_pointer())
        ) == libc::ETIMEDOUT) as i32)
    );
    libcc2rs::c_pthread_mutex_unlock((m_0.with(|v| v.as_pointer())));
    let a: Value<PthreadMutexAttr> = Rc::new(RefCell::new(Default::default()));
    {
        (a.as_pointer()).write(Default::default());
        0
    };
    libcc2rs::c_pthread_mutexattr_settype((a.as_pointer()), (1_i32));
    let rm: Value<PthreadMutex> = Rc::new(RefCell::new(Default::default()));
    libcc2rs::c_pthread_mutex_init((rm.as_pointer()), (a.as_pointer()));
    libcc2rs::c_pthread_mutex_lock((rm.as_pointer()));
    printf!(
        b"%d\n",
        libcc2rs::c_pthread_mutex_trylock((rm.as_pointer()))
    );
    libcc2rs::c_pthread_mutex_unlock((rm.as_pointer()));
    libcc2rs::c_pthread_mutex_unlock((rm.as_pointer()));
    libcc2rs::c_pthread_mutex_destroy((rm.as_pointer()));
    printf!(
        b"%d %d\n",
        libcc2rs::c_sem_trywait((sem_10.with(|v| v.as_pointer()))),
        (((libcc2rs::cpp2rust_errno().read()) == libc::EAGAIN) as i32)
    );
    printf!(
        b"%d\n",
        ((libcc2rs::thread_id()) == (libcc2rs::thread_id())) as i32
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = m_0.with(|_| ());
    let _ = c_1.with(|_| ());
    let _ = once_2.with(|_| ());
    let _ = key_3.with(|_| ());
    let _ = rw_4.with(|_| ());
    let _ = queue_5.with(|_| ());
    let _ = head_6.with(|_| ());
    let _ = tail_7.with(|_| ());
    let _ = done_8.with(|_| ());
    let _ = sem_10.with(|_| ());
    let _ = bar_11.with(|_| ());
    let _ = inits_12.with(|_| ());
}
