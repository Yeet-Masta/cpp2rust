extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct anon_0 {
    #[offset(0)]
    pub __low: u32,
    #[offset(4)]
    pub __high: u32,
}
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct __atomic_wide_counter {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl __atomic_wide_counter {
    pub fn __value64(this: Ptr<Self>) -> Ptr<u64> {
        this.reinterpret_cast()
    }
    pub fn __value32(this: Ptr<Self>) -> Ptr<anon_0> {
        this.reinterpret_cast()
    }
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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(56)]
pub struct __pthread_rwlock_arch_t {
    #[offset(0)]
    pub __readers: u32,
    #[offset(4)]
    pub __writers: u32,
    #[offset(8)]
    pub __wrphase_futex: u32,
    #[offset(12)]
    pub __writers_futex: u32,
    #[offset(16)]
    pub __pad3: u32,
    #[offset(20)]
    pub __pad4: u32,
    #[offset(24)]
    pub __cur_writer: i32,
    #[offset(28)]
    pub __shared: i32,
    #[offset(32)]
    pub __rwelision: i8,
    #[offset(33)]
    #[byte_size(7)]
    #[array_len(7)]
    pub __pad1: Box<[u8]>,
    #[offset(40)]
    pub __pad2: u64,
    #[offset(48)]
    pub __flags: u32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(48)]
pub struct __pthread_cond_s {
    #[offset(0)]
    #[byte_size(8)]
    pub __wseq: __atomic_wide_counter,
    #[offset(8)]
    #[byte_size(8)]
    pub __g1_start: __atomic_wide_counter,
    #[offset(16)]
    #[byte_size(8)]
    #[array_len(2)]
    pub __g_refs: Box<[u32]>,
    #[offset(24)]
    #[byte_size(8)]
    #[array_len(2)]
    pub __g_size: Box<[u32]>,
    #[offset(32)]
    pub __g1_orig_size: u32,
    #[offset(36)]
    pub __wrefs: u32,
    #[offset(40)]
    #[byte_size(8)]
    #[array_len(2)]
    pub __g_signals: Box<[u32]>,
}
libcc2rs::shared_static!(
    pub static m_1: Value<PthreadMutex> = Rc::new(RefCell::new(Default::default()));
);
libcc2rs::shared_static!(
    pub static c_2: Value<PthreadCond> = Rc::new(RefCell::new(Default::default()));
);
libcc2rs::shared_static!(
    pub static once_3: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::shared_static!(
    pub static key_4: Value<u32> = Rc::new(RefCell::new(0_u32));
);
libcc2rs::shared_static!(
    pub static rw_5: Value<PthreadRwLock> = Rc::new(RefCell::new(Default::default()));
);
libcc2rs::shared_static!(
    pub static queue_6: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..4).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
libcc2rs::shared_static!(
    pub static head_7: Value<i32> = Rc::new(RefCell::new(0_i32));
);
libcc2rs::shared_static!(
    pub static tail_8: Value<i32> = Rc::new(RefCell::new(0_i32));
);
libcc2rs::shared_static!(
    pub static done_9: Value<i32> = Rc::new(RefCell::new(0_i32));
);
libcc2rs::thread_static!(
    pub static mine_10: Value<i32> = Rc::new(RefCell::new(5));
);
libcc2rs::shared_static!(
    pub static sem_11: Value<Semaphore> = Rc::new(RefCell::new(Default::default()));
);
libcc2rs::shared_static!(
    pub static bar_12: Value<PthreadBarrier> = Rc::new(RefCell::new(Default::default()));
);
libcc2rs::shared_static!(
    pub static inits_13: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn init_14() {
    (*inits_13.with(Value::clone).borrow_mut()).postfix_inc();
}
pub fn del_15(mut p: AnyPtr) {
    libcc2rs::c_pthread_mutex_lock((m_1.with(|v| v.as_pointer())));
    printf!(b"del %d\n", (p.reinterpret_cast::<i32>().read()));
    libcc2rs::c_pthread_mutex_unlock((m_1.with(|v| v.as_pointer())));
    libcc2rs::c_free(((p).clone()));
}
pub fn producer_16(mut p: AnyPtr) -> AnyPtr {
    libcc2rs::c_pthread_once(
        (once_3.with(|v| v.as_pointer())),
        (FnPtr::<fn()>::new(init_14)),
    );
    {
        let mut i: i32 = 1;
        'loop_: while (i <= 20) {
            'for_body: {
                libcc2rs::c_pthread_mutex_lock((m_1.with(|v| v.as_pointer())));
                'loop_: while ((tail_8.with(|rc| *rc.borrow()) - head_7.with(|rc| *rc.borrow()))
                    == 4)
                {
                    libcc2rs::c_pthread_cond_wait(
                        (c_2.with(|v| v.as_pointer())),
                        (m_1.with(|v| v.as_pointer())),
                    );
                }
                (*queue_6.with(Value::clone).borrow_mut())
                    [((*tail_8.with(Value::clone).borrow_mut()).postfix_inc() % 4) as usize] = i;
                libcc2rs::c_pthread_cond_broadcast((c_2.with(|v| v.as_pointer())));
                libcc2rs::c_pthread_mutex_unlock((m_1.with(|v| v.as_pointer())));
            }
            i.postfix_inc();
        }
    }
    return (AnyPtr::default());
}
pub fn consumer_17(mut p: AnyPtr) -> AnyPtr {
    let mut sum: i64 = 0_i64;
    libcc2rs::c_pthread_once(
        (once_3.with(|v| v.as_pointer())),
        (FnPtr::<fn()>::new(init_14)),
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 20) {
            'for_body: {
                libcc2rs::c_pthread_mutex_lock((m_1.with(|v| v.as_pointer())));
                'loop_: while (tail_8.with(|rc| *rc.borrow()) == head_7.with(|rc| *rc.borrow())) {
                    libcc2rs::c_pthread_cond_wait(
                        (c_2.with(|v| v.as_pointer())),
                        (m_1.with(|v| v.as_pointer())),
                    );
                }
                sum += (({
                    let __idx0 =
                        ((*head_7.with(Value::clone).borrow_mut()).postfix_inc() % 4) as usize;
                    queue_6.with(|rc| rc.borrow()[__idx0])
                }) as i64);
                libcc2rs::c_pthread_cond_broadcast((c_2.with(|v| v.as_pointer())));
                libcc2rs::c_pthread_mutex_unlock((m_1.with(|v| v.as_pointer())));
            }
            i.postfix_inc();
        }
    }
    let mut k: Ptr<i32> =
        libcc2rs::c_malloc((::std::mem::size_of::<i32>())).reinterpret_cast::<i32>();
    k.write(77);
    libcc2rs::c_pthread_setspecific((key_4.with(|rc| *rc.borrow())), ((k).to_any()));
    (*mine_10.with(Value::clone).borrow_mut()).postfix_inc();
    libcc2rs::c_pthread_exit(
        (<AnyPtr>::from_int((sum + (mine_10.with(|rc| *rc.borrow()) as i64)) as usize)),
    );
    panic!("ub: non-void function does not return a value")
}
pub fn bw_18(mut p: AnyPtr) -> AnyPtr {
    let mut r: Ptr<i32> = p.reinterpret_cast::<i32>();
    libcc2rs::c_pthread_rwlock_wrlock((rw_5.with(|v| v.as_pointer())));
    (*n_19.with(Value::clone).borrow_mut()).postfix_inc();
    libcc2rs::c_pthread_rwlock_unlock((rw_5.with(|v| v.as_pointer())));
    let __rhs =
        ((libcc2rs::c_pthread_barrier_wait((bar_12.with(|v| v.as_pointer()))) == -1_i32) as i32);
    r.write(__rhs);
    libcc2rs::c_pthread_rwlock_rdlock((rw_5.with(|v| v.as_pointer())));
    let mut v: i32 = n_19.with(|rc| *rc.borrow());
    libcc2rs::c_pthread_rwlock_unlock((rw_5.with(|v| v.as_pointer())));
    libcc2rs::c_sem_post((sem_11.with(|v| v.as_pointer())));
    return <AnyPtr>::from_int((v as i64) as usize);
}
libcc2rs::shared_static!(
    static n_19: Value<i32> = Rc::new(RefCell::new(0_i32));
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
        (key_4.with(|v| v.as_pointer())),
        (FnPtr::<fn(AnyPtr)>::new(del_15)),
    );
    libcc2rs::c_pthread_create(
        (p.as_pointer()),
        (Ptr::<PthreadAttr>::null()),
        (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(producer_16)),
        (AnyPtr::default()),
    );
    libcc2rs::c_pthread_create(
        (q.as_pointer()),
        (Ptr::<PthreadAttr>::null()),
        (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(consumer_17)),
        (AnyPtr::default()),
    );
    libcc2rs::c_pthread_join(({ (*p.borrow()) }), (r.as_pointer()));
    let mut joined: i32 = (((*r.borrow()).is_null()) as i32);
    libcc2rs::c_pthread_join(({ (*q.borrow()) }), (r.as_pointer()));
    printf!(b"%d\n", joined);
    printf!(
        b"%ld %d %d\n",
        ((*r.borrow()).to_int() as i64),
        mine_10.with(|rc| *rc.borrow()),
        inits_13.with(|rc| *rc.borrow())
    );
    let t: Value<Box<[u64]>> = Rc::new(RefCell::new((0..3).map(|_| 0_u64).collect::<Box<[u64]>>()));
    let s: Value<Box<[i32]>> = Rc::new(RefCell::new((0..3).map(|_| 0_i32).collect::<Box<[i32]>>()));
    libcc2rs::c_pthread_barrier_init((bar_12.with(|v| v.as_pointer())), (3_u32));
    libcc2rs::c_sem_init((sem_11.with(|v| v.as_pointer())), (0_u32));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                libcc2rs::c_pthread_create(
                    (t.decay().offset(i)),
                    (Ptr::<PthreadAttr>::null()),
                    (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(bw_18)),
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
                libcc2rs::c_sem_wait((sem_11.with(|v| v.as_pointer())));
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
    libcc2rs::c_pthread_mutex_lock((m_1.with(|v| v.as_pointer())));
    printf!(
        b"%d\n",
        ((libcc2rs::c_pthread_cond_timedwait(
            (c_2.with(|v| v.as_pointer())),
            (m_1.with(|v| v.as_pointer())),
            (ts.as_pointer())
        ) == libc::ETIMEDOUT) as i32)
    );
    libcc2rs::c_pthread_mutex_unlock((m_1.with(|v| v.as_pointer())));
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
        libcc2rs::c_sem_trywait((sem_11.with(|v| v.as_pointer()))),
        (((libcc2rs::cpp2rust_errno().read()) == libc::EAGAIN) as i32)
    );
    printf!(
        b"%d\n",
        ((libcc2rs::thread_id()) == (libcc2rs::thread_id())) as i32
    );
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
libcc2rs::foreign_struct!(__pthread_cond_s);
libcc2rs::foreign_struct!(__atomic_wide_counter);
libcc2rs::foreign_struct!(anon_0);
libcc2rs::foreign_struct!(__pthread_rwlock_arch_t);
pub fn __cpp2rust_init_globals() {
    let _ = m_1.with(|_| ());
    let _ = c_2.with(|_| ());
    let _ = once_3.with(|_| ());
    let _ = key_4.with(|_| ());
    let _ = rw_5.with(|_| ());
    let _ = queue_6.with(|_| ());
    let _ = head_7.with(|_| ());
    let _ = tail_8.with(|_| ());
    let _ = done_9.with(|_| ());
    let _ = sem_11.with(|_| ());
    let _ = bar_12.with(|_| ());
    let _ = inits_13.with(|_| ());
}
