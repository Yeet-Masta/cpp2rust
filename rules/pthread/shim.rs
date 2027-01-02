// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::collections::BTreeMap;
use std::ffi::CString;
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

use crate::{
    AnyPtr, ByteRepr, CopyConstructible, DefaultConstructible, FnPtr, MoveConstructible, Ptr,
    Record, Swappable, Timespec, TriviallyCopyable, TriviallyDefaultConstructible, VaArg, VaArgGet,
    ZeroInitialization, cancel, cpp2rust_errno, cpp2rust_errno_unsafe, cpp2rust_exit,
    end_if_cancelled, exit_thread, notify_threads, run_thread, run_thread_destructors,
    spawn_thread, thread_id, wait_until, with_foreign_errno, without_foreign_turn,
};

// The thread that has the mutex, or 0, and how many times.
#[derive(
    Clone,
    Record,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(size_of::<::libc::pthread_mutex_t>())]
pub struct PthreadMutex {
    #[offset(0)]
    pub(crate) owner: u64,
    #[offset(8)]
    pub(crate) kind: i32,
    #[offset(12)]
    pub(crate) count: u32,
}

#[derive(
    Clone,
    Record,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(size_of::<::libc::pthread_mutexattr_t>())]
pub struct PthreadMutexAttr {
    #[offset(0)]
    pub(crate) kind: i32,
}

// A thread that waits has a number less than next, and stops when released is
// more than it.
#[derive(
    Clone,
    Record,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(size_of::<::libc::pthread_cond_t>())]
pub struct PthreadCond {
    #[offset(0)]
    pub(crate) next: u64,
    #[offset(8)]
    pub(crate) released: u64,
    #[offset(16)]
    pub(crate) clock: i32,
}

#[derive(
    Clone,
    Record,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(size_of::<::libc::pthread_condattr_t>())]
pub struct PthreadCondAttr {
    #[offset(0)]
    pub(crate) clock: i32,
}

#[derive(
    Clone,
    Record,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(size_of::<::libc::pthread_attr_t>())]
pub struct PthreadAttr {
    #[offset(0)]
    pub(crate) detached: i32,
    #[offset(4)]
    pub(crate) policy: i32,
    // 0 is the default size.
    #[offset(8)]
    pub(crate) stack: u64,
    // One more than the size, or 0 for the default.
    #[offset(16)]
    pub(crate) guard: u64,
    #[offset(24)]
    pub(crate) inherit: i32,
    #[offset(28)]
    pub(crate) priority: i32,
    #[offset(32)]
    pub(crate) address: AnyPtr,
    // A copy of the set of processors.
    #[offset(40)]
    pub(crate) cpus: AnyPtr,
    // With the bit HAS_MASK, if there is one.
    #[offset(48)]
    pub(crate) mask: u64,
}

#[derive(
    Clone,
    Record,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(size_of::<::libc::pthread_rwlock_t>())]
pub struct PthreadRwLock {
    #[offset(0)]
    pub(crate) writer: u64,
    #[offset(8)]
    pub(crate) readers: u32,
}

#[derive(
    Clone,
    Record,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(size_of::<::libc::pthread_rwlockattr_t>())]
pub struct PthreadRwLockAttr {
    #[offset(0)]
    pub(crate) kind: i32,
    #[offset(4)]
    pub(crate) shared: i32,
}

// The round ends when count threads wait.
#[derive(
    Clone,
    Record,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(size_of::<::libc::pthread_barrier_t>())]
pub struct PthreadBarrier {
    #[offset(0)]
    pub(crate) round: u64,
    #[offset(8)]
    pub(crate) count: u32,
    #[offset(12)]
    pub(crate) waiting: u32,
}

#[derive(
    Clone,
    Record,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(size_of::<::libc::pthread_barrierattr_t>())]
pub struct PthreadBarrierAttr {
    #[offset(0)]
    pub(crate) shared: i32,
}

#[derive(
    Clone,
    Record,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(size_of::<::libc::sem_t>())]
pub struct Semaphore {
    #[offset(0)]
    pub(crate) value: u32,
    // The address of the one of C that sem_open returned, or 0.
    #[offset(8)]
    native: usize,
}

impl ByteRepr for ::libc::pthread_mutex_t {}
impl ByteRepr for ::libc::pthread_mutexattr_t {}
impl ByteRepr for ::libc::pthread_cond_t {}
impl ByteRepr for ::libc::pthread_condattr_t {}
impl ByteRepr for ::libc::pthread_attr_t {}
impl ByteRepr for ::libc::pthread_rwlock_t {}
impl ByteRepr for ::libc::pthread_rwlockattr_t {}
impl ByteRepr for ::libc::pthread_barrier_t {}
impl ByteRepr for ::libc::pthread_barrierattr_t {}
impl ByteRepr for ::libc::sem_t {}

crate::constructor::impl_trivial_copy_move!(
    ::libc::pthread_mutex_t,
    ::libc::pthread_mutexattr_t,
    ::libc::pthread_cond_t,
    ::libc::pthread_condattr_t,
    ::libc::pthread_attr_t,
    ::libc::pthread_rwlock_t,
    ::libc::pthread_rwlockattr_t,
    ::libc::pthread_barrier_t,
    ::libc::pthread_barrierattr_t,
    ::libc::sem_t,
);

crate::constructor::impl_default_by_zeroed!(
    ::libc::pthread_mutex_t,
    ::libc::pthread_mutexattr_t,
    ::libc::pthread_cond_t,
    ::libc::pthread_condattr_t,
    ::libc::pthread_attr_t,
    ::libc::pthread_rwlock_t,
    ::libc::pthread_rwlockattr_t,
    ::libc::pthread_barrier_t,
    ::libc::pthread_barrierattr_t,
    ::libc::sem_t,
);

struct Thread {
    // Whether it ended, with the result.
    result: Option<AnyPtr>,
    detached: bool,
}

type Destructor = FnPtr<fn(AnyPtr)>;

#[derive(Default)]
struct Threads {
    threads: BTreeMap<u64, Thread>,
    keys: Vec<Option<Destructor>>,
    values: BTreeMap<(u64, u32), AnyPtr>,
    // The value that pthread_exit was called with, by thread.
    exits: BTreeMap<u64, AnyPtr>,
    names: BTreeMap<u64, Vec<u8>>,
    // The state and the type of the cancellation, by thread.
    cancellation: BTreeMap<(u64, bool), i32>,
    fork_handlers: Vec<[ForkHandler; 3]>,
}

crate::thread::runtime_static! {
    static THREADS: std::cell::RefCell<Threads> = std::cell::RefCell::default();
}

// The destructors of the values of the keys may set others.
fn destroy_thread_values(id: u64) {
    loop {
        let next = THREADS.with_borrow_mut(|threads| {
            let key = *threads.values.range((id, 0)..=(id, u32::MAX)).next()?.0;
            let value = threads.values.remove(&key)?;
            Some((threads.keys[key.1 as usize].clone(), value))
        });
        let Some((destructor, value)) = next else {
            return;
        };
        if let Some(destructor) = destructor
            && !destructor.is_null()
            && !value.is_null()
        {
            destructor.call(value);
        }
    }
}

pub fn c_pthread_create(
    thread: Ptr<u64>,
    attr: Ptr<PthreadAttr>,
    start: FnPtr<fn(AnyPtr) -> AnyPtr>,
    arg: AnyPtr,
) -> i32 {
    let detached = !attr.is_null() && attr.with(|attr| attr.detached == PTHREAD_CREATE_DETACHED);
    #[cfg(target_os = "linux")]
    let (mask, cpus) = if attr.is_null() {
        (0, None)
    } else {
        attr.with(|attr| {
            let cpus = attr.cpus.reinterpret_cast::<u8>();
            let cpus = (!cpus.is_null()).then(|| cpus.with_slice(cpus.len(), <[u8]>::to_vec));
            (attr.mask, cpus)
        })
    };
    let started = spawn_thread(move || {
        #[cfg(target_os = "linux")]
        crate::apply_attributes(mask, cpus);
        let id = thread_id();
        let result = run_thread(move || start.call(arg))
            .or_else(|| THREADS.with_borrow_mut(|threads| threads.exits.remove(&id)))
            .unwrap_or_default();
        run_thread_destructors();
        destroy_thread_values(id);
        THREADS.with_borrow_mut(|threads| {
            if threads.threads[&id].detached {
                threads.threads.remove(&id);
            } else if let Some(thread) = threads.threads.get_mut(&id) {
                thread.result = Some(result);
            }
        });
    });
    let Some(id) = started else {
        return libc::EAGAIN;
    };
    // The thread hasn't had a turn yet.
    THREADS.with_borrow_mut(|threads| {
        threads.threads.insert(
            id,
            Thread {
                result: None,
                detached,
            },
        )
    });
    thread.write(id);
    0
}

const PTHREAD_CREATE_DETACHED: i32 = 1;

const PTHREAD_CANCEL_DISABLE: i32 = if cfg!(target_os = "linux") { 1 } else { 0 };

const MAIN_THREAD: u64 = 1;

pub fn c_pthread_join(id: u64, result: Ptr<AnyPtr>) -> i32 {
    join(id, result, None)
}

pub fn c_pthread_tryjoin_np(id: u64, result: Ptr<AnyPtr>) -> i32 {
    match join(id, result, Some(Instant::now())) {
        libc::ETIMEDOUT => libc::EBUSY,
        error => error,
    }
}

pub fn c_pthread_timedjoin_np(id: u64, result: Ptr<AnyPtr>, time: Ptr<Timespec>) -> i32 {
    c_pthread_clockjoin_np(id, result, libc::CLOCK_REALTIME, time)
}

pub fn c_pthread_clockjoin_np(
    id: u64,
    result: Ptr<AnyPtr>,
    clock: i32,
    time: Ptr<Timespec>,
) -> i32 {
    join(id, result, deadline(&time, clock))
}

fn join(id: u64, result: Ptr<AnyPtr>, deadline: Option<Instant>) -> i32 {
    if id == thread_id() {
        return libc::EDEADLK;
    }
    if THREADS.with_borrow(|threads| threads.threads.get(&id).is_none_or(|t| t.detached)) {
        return libc::ESRCH;
    }
    end_if_cancelled();
    let mut has_ended = false;
    wait_until(deadline, || {
        has_ended = THREADS
            .with_borrow(|threads| threads.threads.get(&id).is_none_or(|t| t.result.is_some()));
        has_ended || is_cancelled()
    });
    if !has_ended {
        end_if_cancelled();
        return libc::ETIMEDOUT;
    }
    let thread = THREADS.with_borrow_mut(|threads| threads.threads.remove(&id));
    if !result.is_null() {
        result.write(thread.and_then(|thread| thread.result).unwrap_or_default());
    }
    0
}

pub fn c_pthread_detach(id: u64) -> i32 {
    THREADS.with_borrow_mut(|threads| match threads.threads.get_mut(&id) {
        None => libc::ESRCH,
        Some(thread) if thread.detached => libc::EINVAL,
        Some(thread) => {
            thread.detached = true;
            if thread.result.is_some() {
                threads.threads.remove(&id);
            }
            0
        }
    })
}

pub fn c_pthread_exit(result: AnyPtr) {
    let id = thread_id();
    if id == MAIN_THREAD {
        // The program ends with the last thread.
        run_thread_destructors();
        wait_until(None, || {
            THREADS.with_borrow(|threads| threads.threads.values().all(|t| t.result.is_some()))
        });
        cpp2rust_exit(0)
    }
    THREADS.with_borrow_mut(|threads| threads.exits.insert(id, result));
    cancel::disable(id, true);
    exit_thread()
}

fn is_cancelled() -> bool {
    cancel::is_pending(thread_id())
}

fn is_thread(id: u64) -> bool {
    id == thread_id()
        || id == MAIN_THREAD
        || THREADS.with_borrow(|threads| threads.threads.contains_key(&id))
}

pub fn c_pthread_cancel(id: u64) -> i32 {
    if !is_thread(id) {
        return libc::ESRCH;
    }
    cancel::request(id);
    notify_threads();
    0
}

pub fn c_pthread_kill(id: u64, signal: i32) -> i32 {
    if !is_thread(id) {
        return libc::ESRCH;
    }
    if id == thread_id() {
        return unsafe { libc::pthread_kill(libc::pthread_self(), signal) };
    }
    cancel::send_signal(id, signal)
}

fn deadline(time: &Ptr<Timespec>, clock: i32) -> Option<Instant> {
    let (seconds, nanos) = time.with(|time| (time.tv_sec, time.tv_nsec));
    let time = Duration::new(seconds.max(0) as u64, nanos.clamp(0, 999_999_999) as u32);
    let id = if clock == libc::CLOCK_MONOTONIC {
        nix::time::ClockId::CLOCK_MONOTONIC
    } else {
        nix::time::ClockId::CLOCK_REALTIME
    };
    let now = Duration::from(nix::time::clock_gettime(id).expect("the time of the clock"));
    Instant::now().checked_add(time.saturating_sub(now))
}

// Waits as wait_until, and returns 0, or ETIMEDOUT after the deadline.
fn wait_for(deadline: Option<Instant>, condition: impl FnMut() -> bool) -> i32 {
    if wait_until(deadline, condition) {
        0
    } else {
        libc::ETIMEDOUT
    }
}

fn set_errno(error: i32) -> i32 {
    if error == 0 {
        return 0;
    }
    cpp2rust_errno().write(error);
    -1
}

pub fn c_pthread_mutex_init(mutex: Ptr<PthreadMutex>, attr: Ptr<PthreadMutexAttr>) -> i32 {
    let kind = if attr.is_null() {
        0
    } else {
        attr.with(|attr| attr.kind)
    };
    mutex.write(PthreadMutex {
        owner: 0,
        kind,
        count: 0,
    });
    0
}

pub fn c_pthread_mutex_destroy(mutex: Ptr<PthreadMutex>) -> i32 {
    if mutex.with(|mutex| mutex.owner != 0) {
        libc::EBUSY
    } else {
        0
    }
}

// The bits of the kind of a mutex, or of its attributes.
pub(crate) const MUTEX_TYPE: i32 = 3;
// Whether the program has to call pthread_mutex_consistent, and whether it
// unlocked the mutex without that.
const MUTEX_INCONSISTENT: i32 = 1 << 2;
const MUTEX_LOST: i32 = 1 << 3;
pub(crate) const MUTEX_CEILING_SHIFT: i32 = 12;
pub(crate) const MUTEX_CEILING: i32 = 0xfff << MUTEX_CEILING_SHIFT;
pub(crate) const MUTEX_PROTOCOL_SHIFT: i32 = 28;
pub(crate) const MUTEX_ROBUST: i32 = 1 << 30;

// Whether the thread that locks the mutex ended.
fn is_abandoned(mutex: &PthreadMutex) -> bool {
    mutex.owner != 0
        && mutex.kind & MUTEX_ROBUST != 0
        && THREADS.with_borrow(|threads| {
            mutex.owner != MAIN_THREAD
                && (threads.threads.get(&mutex.owner)).is_none_or(|thread| thread.result.is_some())
        })
}

pub fn c_pthread_mutex_consistent(mutex: Ptr<PthreadMutex>) -> i32 {
    mutex.with_mut(|mutex| {
        if mutex.kind & MUTEX_INCONSISTENT == 0 {
            return libc::EINVAL;
        }
        mutex.kind &= !MUTEX_INCONSISTENT;
        0
    })
}

pub fn c_pthread_mutex_trylock(mutex: Ptr<PthreadMutex>) -> i32 {
    let id = thread_id();
    mutex.with_mut(|mutex| {
        if mutex.kind & MUTEX_LOST != 0 {
            return libc::ENOTRECOVERABLE;
        }
        if is_abandoned(mutex) {
            mutex.owner = id;
            mutex.count = 1;
            mutex.kind |= MUTEX_INCONSISTENT;
            return libc::EOWNERDEAD;
        }
        let is_recursive = mutex.kind & MUTEX_TYPE == libc::PTHREAD_MUTEX_RECURSIVE;
        if mutex.owner == 0 || (mutex.owner == id && is_recursive) {
            mutex.owner = id;
            mutex.count += 1;
            0
        } else {
            libc::EBUSY
        }
    })
}

fn lock_mutex(mutex: Ptr<PthreadMutex>, deadline: Option<Instant>) -> i32 {
    let id = thread_id();
    if mutex.with(|m| m.owner == id && m.kind & MUTEX_TYPE == libc::PTHREAD_MUTEX_ERRORCHECK) {
        return libc::EDEADLK;
    }
    let mut result = 0;
    let error = wait_for(deadline, || {
        result = c_pthread_mutex_trylock(mutex.clone());
        result != libc::EBUSY
    });
    if error == 0 { result } else { error }
}

pub fn c_pthread_mutex_lock(mutex: Ptr<PthreadMutex>) -> i32 {
    lock_mutex(mutex, None)
}

pub fn c_pthread_mutex_clocklock(mutex: Ptr<PthreadMutex>, clock: i32, time: Ptr<Timespec>) -> i32 {
    lock_mutex(mutex, deadline(&time, clock))
}

pub fn c_pthread_mutex_unlock(mutex: Ptr<PthreadMutex>) -> i32 {
    let id = thread_id();
    let result = mutex.with_mut(|mutex| {
        if mutex.owner != id {
            return libc::EPERM;
        }
        mutex.count -= 1;
        if mutex.count == 0 {
            mutex.owner = 0;
            if mutex.kind & MUTEX_INCONSISTENT != 0 {
                mutex.kind ^= MUTEX_INCONSISTENT | MUTEX_LOST;
            }
        }
        0
    });
    notify_threads();
    result
}

pub fn c_pthread_mutexattr_settype(attr: Ptr<PthreadMutexAttr>, kind: i32) -> i32 {
    if !matches!(kind, 0..=3) {
        return libc::EINVAL;
    }
    attr.with_mut(|attr| attr.kind = attr.kind & !MUTEX_TYPE | kind);
    0
}

pub fn c_pthread_cond_init(cond: Ptr<PthreadCond>, attr: Ptr<PthreadCondAttr>) -> i32 {
    let clock = if attr.is_null() {
        libc::CLOCK_REALTIME
    } else {
        crate::clock_of_condition(&attr)
    };
    cond.write(PthreadCond {
        next: 0,
        released: 0,
        clock,
    });
    0
}

pub fn c_pthread_condattr_setclock(attr: Ptr<PthreadCondAttr>, clock: i32) -> i32 {
    attr.with_mut(|attr| attr.clock = attr.clock & !0xffff | clock);
    0
}

fn wait_cond(cond: Ptr<PthreadCond>, mutex: Ptr<PthreadMutex>, deadline: Option<Instant>) -> i32 {
    end_if_cancelled();
    let number = cond.with_mut(|cond| {
        cond.next += 1;
        cond.next - 1
    });
    // Wait without a recursive lock.
    let count = mutex.with_mut(|mutex| std::mem::replace(&mut mutex.count, 1));
    c_pthread_mutex_unlock(mutex.clone());
    let mut is_released = false;
    let result = wait_for(deadline, || {
        // Another thread may destroy it once it has woken all of them.
        is_released = cond.is_freed() || cond.with(|cond| cond.released > number);
        is_released || is_cancelled()
    });
    if !is_released {
        // There is one waiting thread less, so the numbers of the others don't
        // follow one another. They may wake up for no reason.
        c_pthread_cond_broadcast(cond);
    }
    c_pthread_mutex_lock(mutex.clone());
    mutex.with_mut(|mutex| mutex.count = count);
    if !is_released {
        end_if_cancelled();
    }
    result
}

pub fn c_pthread_cond_wait(cond: Ptr<PthreadCond>, mutex: Ptr<PthreadMutex>) -> i32 {
    wait_cond(cond, mutex, None)
}

pub fn c_pthread_cond_timedwait(
    cond: Ptr<PthreadCond>,
    mutex: Ptr<PthreadMutex>,
    time: Ptr<Timespec>,
) -> i32 {
    let clock = cond.with(|cond| cond.clock);
    c_pthread_cond_clockwait(cond, mutex, clock, time)
}

pub fn c_pthread_cond_clockwait(
    cond: Ptr<PthreadCond>,
    mutex: Ptr<PthreadMutex>,
    clock: i32,
    time: Ptr<Timespec>,
) -> i32 {
    let deadline = deadline(&time, clock);
    wait_cond(cond, mutex, deadline)
}

pub fn c_pthread_cond_signal(cond: Ptr<PthreadCond>) -> i32 {
    cond.with_mut(|cond| cond.released = cond.next.min(cond.released + 1));
    notify_threads();
    0
}

pub fn c_pthread_cond_broadcast(cond: Ptr<PthreadCond>) -> i32 {
    cond.with_mut(|cond| cond.released = cond.next);
    notify_threads();
    0
}

const ONCE_RUNNING: i32 = 1;
const ONCE_DONE: i32 = 2;

pub fn c_pthread_once(once: Ptr<i32>, init: FnPtr<fn()>) -> i32 {
    wait_until(None, || once.read() != ONCE_RUNNING);
    if once.read() != ONCE_DONE {
        once.write(ONCE_RUNNING);
        init.call();
        once.write(ONCE_DONE);
        notify_threads();
    }
    0
}

pub fn c_pthread_key_create(key: Ptr<u32>, destructor: Destructor) -> i32 {
    key.write(THREADS.with_borrow_mut(|threads| {
        threads.keys.push(Some(destructor));
        threads.keys.len() as u32 - 1
    }));
    0
}

pub fn c_pthread_key_delete(key: u32) -> i32 {
    THREADS.with_borrow_mut(|threads| {
        threads.keys[key as usize] = None;
        threads.values.retain(|(_, k), _| *k != key);
    });
    0
}

pub fn c_pthread_getspecific(key: u32) -> AnyPtr {
    let id = thread_id();
    THREADS.with_borrow(|threads| threads.values.get(&(id, key)).cloned().unwrap_or_default())
}

pub fn c_pthread_setspecific(key: u32, value: AnyPtr) -> i32 {
    let id = thread_id();
    THREADS.with_borrow_mut(|threads| threads.values.insert((id, key), value));
    0
}

pub fn c_pthread_rwlock_init(lock: Ptr<PthreadRwLock>) -> i32 {
    lock.write(PthreadRwLock {
        writer: 0,
        readers: 0,
    });
    0
}

pub fn c_pthread_rwlock_tryrdlock(lock: Ptr<PthreadRwLock>) -> i32 {
    lock.with_mut(|lock| {
        if lock.writer != 0 {
            return libc::EBUSY;
        }
        lock.readers += 1;
        0
    })
}

pub fn c_pthread_rwlock_trywrlock(lock: Ptr<PthreadRwLock>) -> i32 {
    let id = thread_id();
    lock.with_mut(|lock| {
        if lock.writer != 0 || lock.readers != 0 {
            return libc::EBUSY;
        }
        lock.writer = id;
        0
    })
}

pub fn c_pthread_rwlock_rdlock(lock: Ptr<PthreadRwLock>) -> i32 {
    wait_for(None, || c_pthread_rwlock_tryrdlock(lock.clone()) == 0)
}

pub fn c_pthread_rwlock_wrlock(lock: Ptr<PthreadRwLock>) -> i32 {
    wait_for(None, || c_pthread_rwlock_trywrlock(lock.clone()) == 0)
}

pub fn c_pthread_rwlock_timedrdlock(lock: Ptr<PthreadRwLock>, time: Ptr<Timespec>) -> i32 {
    c_pthread_rwlock_clockrdlock(lock, libc::CLOCK_REALTIME, time)
}

pub fn c_pthread_rwlock_timedwrlock(lock: Ptr<PthreadRwLock>, time: Ptr<Timespec>) -> i32 {
    c_pthread_rwlock_clockwrlock(lock, libc::CLOCK_REALTIME, time)
}

pub fn c_pthread_rwlock_clockrdlock(
    lock: Ptr<PthreadRwLock>,
    clock: i32,
    time: Ptr<Timespec>,
) -> i32 {
    wait_for(deadline(&time, clock), || {
        c_pthread_rwlock_tryrdlock(lock.clone()) == 0
    })
}

pub fn c_pthread_rwlock_clockwrlock(
    lock: Ptr<PthreadRwLock>,
    clock: i32,
    time: Ptr<Timespec>,
) -> i32 {
    wait_for(deadline(&time, clock), || {
        c_pthread_rwlock_trywrlock(lock.clone()) == 0
    })
}

pub fn c_pthread_rwlock_unlock(lock: Ptr<PthreadRwLock>) -> i32 {
    lock.with_mut(|lock| {
        if lock.writer != 0 {
            lock.writer = 0;
        } else {
            lock.readers -= 1;
        }
    });
    notify_threads();
    0
}

pub fn c_pthread_attr_setstacksize(attr: Ptr<PthreadAttr>, size: usize) -> i32 {
    if size < libc::PTHREAD_STACK_MIN {
        return libc::EINVAL;
    }
    attr.with_mut(|attr| attr.stack = size as u64);
    0
}

pub fn c_pthread_attr_getstacksize(attr: Ptr<PthreadAttr>, size: Ptr<usize>) -> i32 {
    size.write(match attr.with(|attr| attr.stack) {
        0 => 8 << 20,
        size => size as usize,
    });
    0
}

// The names are only known to the program.
pub fn c_pthread_setname_np(id: u64, name: Ptr<i8>) -> i32 {
    let name = name.to_c_u8_bytes();
    if name.len() > 15 {
        return libc::ERANGE;
    }
    THREADS.with_borrow_mut(|threads| threads.names.insert(id, name));
    0
}

pub fn c_pthread_getname_np(id: u64, name: Ptr<i8>, size: usize) -> i32 {
    let mut value = THREADS
        .with_borrow(|threads| threads.names.get(&id).cloned())
        .unwrap_or_else(|| {
            let program = std::env::args_os().next().unwrap_or_default();
            let program = std::path::Path::new(&program).file_name();
            let mut program = program.unwrap_or_default().as_encoded_bytes().to_vec();
            program.truncate(15);
            program
        });
    if size < 16 {
        return libc::ERANGE;
    }
    value.push(0);
    name.write_c_bytes(&value);
    0
}

/// Whether the thread can be cancelled, and the type, which has no effect: a
/// thread ends only in functions that may block.
pub fn c_pthread_setcancel(value: i32, old: Ptr<i32>, is_type: bool) -> i32 {
    if !(0..2).contains(&value) {
        return libc::EINVAL;
    }
    if !is_type {
        cancel::register(thread_id(), unsafe { libc::pthread_self() });
        cancel::disable(thread_id(), value == PTHREAD_CANCEL_DISABLE);
    }
    let key = (thread_id(), is_type);
    let previous = THREADS.with_borrow_mut(|threads| threads.cancellation.insert(key, value));
    if !old.is_null() {
        old.write(previous.unwrap_or(0));
    }
    0
}

type ForkHandler = FnPtr<fn()>;

fn run_fork_handlers(index: usize) {
    let mut handlers: Vec<ForkHandler> = THREADS.with_borrow(|threads| {
        let handlers = threads.fork_handlers.iter();
        handlers.map(|handlers| handlers[index].clone()).collect()
    });
    // Those that run before the fork are called in reverse order.
    if index == 0 {
        handlers.reverse();
    }
    for handler in handlers {
        if !handler.is_null() {
            handler.call();
        }
    }
}

pub(crate) fn with_fork_handlers(fork: impl FnOnce() -> i32) -> i32 {
    run_fork_handlers(0);
    let process = fork();
    run_fork_handlers(if process == 0 { 2 } else { 1 });
    process
}

pub fn c_pthread_atfork(prepare: ForkHandler, parent: ForkHandler, child: ForkHandler) -> i32 {
    THREADS.with_borrow_mut(|threads| threads.fork_handlers.push([prepare, parent, child]));
    0
}

pub mod unsafe_atfork {
    type Handler = Option<unsafe fn()>;

    static HANDLERS: std::sync::Mutex<Vec<[Handler; 3]>> = std::sync::Mutex::new(Vec::new());

    fn run(index: usize) {
        let mut handlers: Vec<Handler> = {
            let handlers = HANDLERS.lock().unwrap();
            handlers.iter().map(|handlers| handlers[index]).collect()
        };
        if index == 0 {
            handlers.reverse();
        }
        for handler in handlers.into_iter().flatten() {
            unsafe { handler() };
        }
    }

    extern "C" fn prepare_fork() {
        run(0);
    }

    extern "C" fn after_fork_in_parent() {
        run(1);
    }

    extern "C" fn after_fork_in_child() {
        run(2);
    }

    /// # Safety
    /// Same contract as C's `pthread_atfork`.
    pub unsafe fn pthread_atfork(prepare: Handler, parent: Handler, child: Handler) -> i32 {
        let mut handlers = HANDLERS.lock().unwrap();
        handlers.push([prepare, parent, child]);
        if handlers.len() > 1 {
            return 0;
        }
        unsafe {
            libc::pthread_atfork(
                Some(prepare_fork),
                Some(after_fork_in_parent),
                Some(after_fork_in_child),
            )
        }
    }
}

pub fn c_pthread_attr_setdetachstate(attr: Ptr<PthreadAttr>, state: i32) -> i32 {
    attr.with_mut(|attr| attr.detached = state);
    0
}

pub fn c_sem_init(sem: Ptr<Semaphore>, value: u32) -> i32 {
    sem.write(Semaphore { value, native: 0 });
    0
}

// The semaphores of sem_open, which processes share, and how often they are
// open.
crate::thread::runtime_static! {
    static NAMED: std::cell::RefCell<BTreeMap<usize, (Ptr<Semaphore>, usize)>> =
        std::cell::RefCell::default();
}

fn native_of(sem: &Ptr<Semaphore>) -> Option<*mut libc::sem_t> {
    let native = sem.with(|sem| sem.native);
    (native != 0).then(|| std::ptr::with_exposed_provenance_mut(native))
}

pub fn c_sem_open(name: Ptr<i8>, flags: i32, va: &[VaArg]) -> Ptr<Semaphore> {
    let name = CString::new(name.to_c_u8_bytes()).expect("no zero is in a C string");
    let native = without_foreign_turn(|| unsafe {
        if flags & libc::O_CREAT == 0 {
            libc::sem_open(name.as_ptr(), flags)
        } else {
            libc::sem_open(name.as_ptr(), flags, u32::get(&va[0]), u32::get(&va[1]))
        }
    });
    if native == libc::SEM_FAILED {
        return Ptr::null();
    }
    let native = native.expose_provenance();
    NAMED.with_borrow_mut(|named| {
        let new = || (Ptr::alloc(Semaphore { value: 0, native }), 0);
        let (sem, count) = named.entry(native).or_insert_with(new);
        *count += 1;
        sem.clone()
    })
}

pub fn c_sem_close(sem: Ptr<Semaphore>) -> i32 {
    let Some(native) = native_of(&sem) else {
        return set_errno(libc::EINVAL);
    };
    NAMED.with_borrow_mut(|named| {
        if let Some((_, count)) = named.get_mut(&native.addr()) {
            *count -= 1;
            if *count == 0 {
                named.remove(&native.addr());
                sem.delete();
            }
        }
    });
    with_foreign_errno(|| unsafe { libc::sem_close(native) })
}

pub fn c_sem_unlink(name: Ptr<i8>) -> i32 {
    let name = CString::new(name.to_c_u8_bytes()).expect("no zero is in a C string");
    with_foreign_errno(|| unsafe { libc::sem_unlink(name.as_ptr()) })
}

fn take_semaphore(sem: &Ptr<Semaphore>) -> bool {
    sem.with_mut(|sem| {
        let any = sem.value > 0;
        sem.value -= any as u32;
        any
    })
}

pub fn c_sem_wait(sem: Ptr<Semaphore>) -> i32 {
    if let Some(native) = native_of(&sem) {
        return without_foreign_turn(|| unsafe { libc::sem_wait(native) });
    }
    end_if_cancelled();
    let mut is_taken = false;
    let result = wait_for(None, || {
        is_taken = take_semaphore(&sem);
        is_taken || is_cancelled()
    });
    if !is_taken {
        end_if_cancelled();
    }
    set_errno(result)
}

pub fn c_sem_trywait(sem: Ptr<Semaphore>) -> i32 {
    if let Some(native) = native_of(&sem) {
        return with_foreign_errno(|| unsafe { libc::sem_trywait(native) });
    }
    set_errno(if take_semaphore(&sem) {
        0
    } else {
        libc::EAGAIN
    })
}

pub fn c_sem_timedwait(sem: Ptr<Semaphore>, time: Ptr<Timespec>) -> i32 {
    c_sem_clockwait(sem, libc::CLOCK_REALTIME, time)
}

pub fn c_sem_clockwait(sem: Ptr<Semaphore>, clock: i32, time: Ptr<Timespec>) -> i32 {
    #[cfg(target_os = "linux")]
    if let Some(native) = native_of(&sem) {
        let time = time.with(Timespec::to_libc);
        return without_foreign_turn(|| unsafe {
            crate::c_api::sem_clockwait(native, clock, &time)
        });
    }
    set_errno(wait_for(deadline(&time, clock), || take_semaphore(&sem)))
}

pub fn c_sem_post(sem: Ptr<Semaphore>) -> i32 {
    if let Some(native) = native_of(&sem) {
        return with_foreign_errno(|| unsafe { libc::sem_post(native) });
    }
    sem.with_mut(|sem| sem.value += 1);
    notify_threads();
    0
}

pub fn c_sem_getvalue(sem: Ptr<Semaphore>, value: Ptr<i32>) -> i32 {
    #[cfg(target_os = "linux")]
    if let Some(native) = native_of(&sem) {
        let mut number = 0;
        let result = with_foreign_errno(|| unsafe { libc::sem_getvalue(native, &mut number) });
        value.write(number);
        return result;
    }
    value.write(sem.with(|sem| sem.value as i32));
    0
}

pub fn c_pthread_barrier_init(barrier: Ptr<PthreadBarrier>, count: u32) -> i32 {
    if count == 0 {
        return libc::EINVAL;
    }
    barrier.write(PthreadBarrier {
        round: 0,
        count,
        waiting: 0,
    });
    0
}

pub fn c_pthread_barrier_wait(barrier: Ptr<PthreadBarrier>) -> i32 {
    let (round, last) = barrier.with_mut(|barrier| {
        let round = barrier.round;
        barrier.waiting += 1;
        let last = barrier.waiting == barrier.count;
        if last {
            barrier.waiting = 0;
            barrier.round += 1;
        }
        (round, last)
    });
    if last {
        notify_threads();
        return libc::PTHREAD_BARRIER_SERIAL_THREAD;
    }
    wait_for(None, || barrier.with(|barrier| barrier.round != round))
}

pub fn c_pthread_spin_trylock(lock: Ptr<i32>) -> i32 {
    if lock.read() != 0 {
        return libc::EBUSY;
    }
    lock.write(1);
    0
}

pub fn c_pthread_spin_lock(lock: Ptr<i32>) -> i32 {
    wait_for(None, || c_pthread_spin_trylock(lock.clone()) == 0)
}

pub fn c_pthread_spin_unlock(lock: Ptr<i32>) -> i32 {
    lock.write(0);
    notify_threads();
    0
}

type StartUnsafe = unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void;

struct StartedUnsafe {
    start: StartUnsafe,
    arg: *mut ::libc::c_void,
}

extern "C-unwind" fn start_unsafe(started: *mut ::libc::c_void) -> *mut ::libc::c_void {
    // SAFETY: it was made by c_pthread_create_unsafe.
    let started = unsafe { Box::from_raw(started.cast::<StartedUnsafe>()) };
    IS_STARTED.set(true);
    let id = unsafe { libc::pthread_self() };
    cancel::register(id as u64, id);
    let result = run_thread(|| unsafe { (started.start)(started.arg) })
        .unwrap_or_else(|| EXIT_UNSAFE.replace(std::ptr::null_mut()));
    run_thread_destructors();
    cancel::unregister(id as u64);
    let mut running = RUNNING.lock().unwrap();
    *running -= 1;
    ENDED.notify_all();
    result
}

static RUNNING: Mutex<usize> = Mutex::new(0);
static ENDED: Condvar = Condvar::new();

thread_local! {
    static IS_STARTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static EXIT_UNSAFE: std::cell::Cell<*mut ::libc::c_void> =
        const { std::cell::Cell::new(std::ptr::null_mut()) };
}

/// # Safety
///
/// As for pthread_create.
pub unsafe fn c_pthread_create_unsafe(
    thread: *mut ::libc::pthread_t,
    attr: *const ::libc::pthread_attr_t,
    start: Option<StartUnsafe>,
    arg: *mut ::libc::c_void,
) -> i32 {
    let started = Box::into_raw(Box::new(StartedUnsafe {
        start: start.expect("ub: null fn pointer call"),
        arg,
    }));
    unsafe {
        let start = std::mem::transmute::<
            extern "C-unwind" fn(*mut ::libc::c_void) -> *mut ::libc::c_void,
            extern "C" fn(*mut ::libc::c_void) -> *mut ::libc::c_void,
        >(start_unsafe);
        *RUNNING.lock().unwrap() += 1;
        let error = libc::pthread_create(thread, attr, start, started.cast());
        if error != 0 {
            *RUNNING.lock().unwrap() -= 1;
            drop(Box::from_raw(started));
        }
        error
    }
}

pub fn c_pthread_exit_unsafe(result: *mut ::libc::c_void) {
    if !IS_STARTED.get() {
        // The program ends with the last thread.
        run_thread_destructors();
        drop(ENDED.wait_while(RUNNING.lock().unwrap(), |running| *running > 0));
        cpp2rust_exit(0)
    }
    EXIT_UNSAFE.set(result);
    cancel::disable(id_unsafe(), true);
    exit_thread()
}

fn id_unsafe() -> u64 {
    unsafe { libc::pthread_self() as u64 }
}

pub fn c_pthread_testcancel_unsafe() {
    if cancel::take(id_unsafe()) {
        c_pthread_exit_unsafe(std::ptr::without_provenance_mut(usize::MAX));
    }
}

/// # Safety
/// The thread exists.
pub unsafe fn c_pthread_cancel_unsafe(id: libc::pthread_t) -> i32 {
    // It may not run yet.
    cancel::register(id, id);
    cancel::request(id);
    0
}

/// # Safety
/// The pointer is null or valid.
pub unsafe fn c_pthread_setcancelstate_unsafe(state: i32, old: *mut i32) -> i32 {
    if !(0..2).contains(&state) {
        return libc::EINVAL;
    }
    let id = id_unsafe();
    cancel::register(id, id as libc::pthread_t);
    let was_disabled = cancel::disable(id, state == PTHREAD_CANCEL_DISABLE);
    if !old.is_null() {
        unsafe { *old = (was_disabled == (PTHREAD_CANCEL_DISABLE == 1)) as i32 };
    }
    0
}

/// Calls a function of C at which the thread may be cancelled. A signal
/// interrupts it then.
pub fn cancellable<R>(call: impl FnOnce() -> R) -> R {
    c_pthread_testcancel_unsafe();
    let old = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
    let errno = unsafe { cpp2rust_errno_unsafe() };
    unsafe { *errno = 0 };
    let result = call();
    match unsafe { *errno } {
        0 => unsafe { *errno = old },
        libc::EINTR => c_pthread_testcancel_unsafe(),
        _ => {}
    }
    result
}

/// The same for one that waits for the condition variable, which can't be
/// interrupted.
pub fn cancellable_wait<R>(cond: *mut libc::pthread_cond_t, wait: impl FnOnce() -> R) -> R {
    c_pthread_testcancel_unsafe();
    let id = id_unsafe();
    cancel::set_condition(id, cond.addr());
    let result = wait();
    cancel::set_condition(id, 0);
    c_pthread_testcancel_unsafe();
    result
}

// The functions that the libc crate doesn't have.
unsafe extern "C" {
    fn pthread_rwlock_timedrdlock(
        lock: *mut ::libc::pthread_rwlock_t,
        time: *const ::libc::timespec,
    ) -> i32;
    fn pthread_rwlock_timedwrlock(
        lock: *mut ::libc::pthread_rwlock_t,
        time: *const ::libc::timespec,
    ) -> i32;
    #[cfg(target_os = "linux")]
    fn pthread_cond_clockwait(
        cond: *mut ::libc::pthread_cond_t,
        mutex: *mut ::libc::pthread_mutex_t,
        clock: ::libc::clockid_t,
        time: *const ::libc::timespec,
    ) -> i32;
    #[cfg(target_os = "linux")]
    fn pthread_mutex_clocklock(
        mutex: *mut ::libc::pthread_mutex_t,
        clock: ::libc::clockid_t,
        time: *const ::libc::timespec,
    ) -> i32;
}

/// # Safety
///
/// As for pthread_rwlock_timedrdlock.
pub unsafe fn c_pthread_rwlock_timedrdlock_unsafe(
    lock: *mut ::libc::pthread_rwlock_t,
    time: *const ::libc::timespec,
) -> i32 {
    unsafe { pthread_rwlock_timedrdlock(lock, time) }
}

/// # Safety
///
/// As for pthread_rwlock_timedwrlock.
pub unsafe fn c_pthread_rwlock_timedwrlock_unsafe(
    lock: *mut ::libc::pthread_rwlock_t,
    time: *const ::libc::timespec,
) -> i32 {
    unsafe { pthread_rwlock_timedwrlock(lock, time) }
}

/// # Safety
///
/// As for pthread_cond_clockwait.
#[cfg(target_os = "linux")]
pub unsafe fn c_pthread_cond_clockwait_unsafe(
    cond: *mut ::libc::pthread_cond_t,
    mutex: *mut ::libc::pthread_mutex_t,
    clock: ::libc::clockid_t,
    time: *const ::libc::timespec,
) -> i32 {
    unsafe { pthread_cond_clockwait(cond, mutex, clock, time) }
}

/// # Safety
///
/// As for pthread_mutex_clocklock.
#[cfg(target_os = "linux")]
pub unsafe fn c_pthread_mutex_clocklock_unsafe(
    mutex: *mut ::libc::pthread_mutex_t,
    clock: ::libc::clockid_t,
    time: *const ::libc::timespec,
) -> i32 {
    unsafe { pthread_mutex_clocklock(mutex, clock, time) }
}

pub fn c_sysconf(name: i32) -> i64 {
    // SAFETY: it takes any name.
    unsafe { libc::sysconf(name) }
}

#[cfg(target_os = "linux")]
pub fn c_pthread_getattr_np(thread: u64, attr: Ptr<PthreadAttr>) -> i32 {
    // The program can't access the stack, but use its size.
    // SAFETY: the function initializes the attributes.
    let stack = unsafe {
        let mut native = std::mem::zeroed();
        let mut size = 0;
        if libc::pthread_getattr_np(libc::pthread_self(), &mut native) == 0 {
            libc::pthread_attr_getstacksize(&native, &mut size);
            libc::pthread_attr_destroy(&mut native);
        }
        size as u64
    };
    let detached = THREADS.with_borrow(|threads| {
        let thread = threads.threads.get(&thread);
        thread.is_some_and(|thread| thread.detached)
    });
    attr.write(PthreadAttr {
        detached: if detached { PTHREAD_CREATE_DETACHED } else { 0 },
        stack,
        ..PthreadAttr::default()
    });
    0
}
