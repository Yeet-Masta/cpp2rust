// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The attributes of threads and of what synchronizes them, and the scheduling of
// threads. Those of a mutex have the same bits as in glibc, as the objects are
// as small as there.

use crate::{
    AnyPtr, PthreadAttr, PthreadBarrierAttr, PthreadCondAttr, PthreadMutex, PthreadMutexAttr,
    PthreadRwLockAttr, Ptr,
};
use crate::{MUTEX_CEILING, MUTEX_CEILING_SHIFT, MUTEX_PROTOCOL_SHIFT, MUTEX_TYPE};
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};

const MUTEX_SHARED: i32 = 1 << 31;
const CONDITION_SHARED: i32 = 1 << 16;
// The page that protects a stack.
const GUARD: u64 = 4096;

// Writes a result of a function, which then returns 0.
fn give<T: crate::ByteRepr + crate::TriviallyCopyable + 'static>(to: Ptr<T>, value: T) -> i32 {
    to.write(value);
    0
}

// Sets an attribute, or returns EINVAL if the value isn't in the range.
fn set(is_valid: bool, change: impl FnOnce()) -> i32 {
    if !is_valid {
        return libc::EINVAL;
    }
    change();
    0
}

pub fn c_pthread_attr_getdetachstate(attr: Ptr<PthreadAttr>, state: Ptr<i32>) -> i32 {
    give(state, attr.with(|attr| attr.detached))
}

pub fn c_pthread_attr_getguardsize(attr: Ptr<PthreadAttr>, size: Ptr<usize>) -> i32 {
    let guard = attr.with(|attr| attr.guard);
    give(size, guard.checked_sub(1).unwrap_or(GUARD) as usize)
}

pub fn c_pthread_attr_setguardsize(attr: Ptr<PthreadAttr>, size: usize) -> i32 {
    set(true, || attr.with_mut(|attr| attr.guard = size as u64 + 1))
}

pub fn c_pthread_attr_getschedpolicy(attr: Ptr<PthreadAttr>, policy: Ptr<i32>) -> i32 {
    give(policy, attr.with(|attr| attr.policy))
}

pub fn c_pthread_attr_setschedpolicy(attr: Ptr<PthreadAttr>, policy: i32) -> i32 {
    let is_valid = matches!(
        policy,
        libc::SCHED_OTHER | libc::SCHED_FIFO | libc::SCHED_RR
    );
    set(is_valid, || attr.with_mut(|attr| attr.policy = policy))
}

pub fn c_pthread_attr_getinheritsched(attr: Ptr<PthreadAttr>, inherit: Ptr<i32>) -> i32 {
    give(inherit, attr.with(|attr| attr.inherit))
}

pub fn c_pthread_attr_setinheritsched(attr: Ptr<PthreadAttr>, inherit: i32) -> i32 {
    set(matches!(inherit, 0 | 1), || {
        attr.with_mut(|attr| attr.inherit = inherit)
    })
}

pub fn c_pthread_attr_getscope(_attr: Ptr<PthreadAttr>, scope: Ptr<i32>) -> i32 {
    give(scope, 0)
}

pub fn c_pthread_attr_setscope(_attr: Ptr<PthreadAttr>, scope: i32) -> i32 {
    match scope {
        0 => 0,
        // PTHREAD_SCOPE_PROCESS
        1 => libc::ENOTSUP,
        _ => libc::EINVAL,
    }
}

/// A thread never uses the stack that the program gives.
pub fn c_pthread_attr_getstack(
    attr: Ptr<PthreadAttr>,
    stack: Ptr<AnyPtr>,
    size: Ptr<usize>,
) -> i32 {
    stack.write(attr.with(|attr| attr.address.clone()));
    crate::c_pthread_attr_getstacksize(attr, size)
}

pub fn c_pthread_attr_setstack(attr: Ptr<PthreadAttr>, stack: AnyPtr, size: usize) -> i32 {
    let error = crate::c_pthread_attr_setstacksize(attr.clone(), size);
    if error == 0 {
        attr.with_mut(|attr| attr.address = stack);
    }
    error
}

fn get_bits(attr: Ptr<PthreadMutexAttr>, to: Ptr<i32>, mask: i32, shift: i32) -> i32 {
    give(
        to,
        attr.with(|attr| ((attr.kind & mask) as u32 >> shift) as i32),
    )
}

fn set_bits(attr: Ptr<PthreadMutexAttr>, value: i32, mask: i32, shift: i32) -> i32 {
    set(true, || {
        attr.with_mut(|attr| attr.kind = attr.kind & !mask | value << shift)
    })
}

pub fn c_pthread_mutexattr_gettype(attr: Ptr<PthreadMutexAttr>, kind: Ptr<i32>) -> i32 {
    get_bits(attr, kind, MUTEX_TYPE, 0)
}

pub fn c_pthread_mutexattr_getpshared(attr: Ptr<PthreadMutexAttr>, shared: Ptr<i32>) -> i32 {
    get_bits(attr, shared, MUTEX_SHARED, 31)
}

pub fn c_pthread_mutexattr_setpshared(attr: Ptr<PthreadMutexAttr>, shared: i32) -> i32 {
    if !matches!(shared, 0 | 1) {
        return libc::EINVAL;
    }
    set_bits(attr, shared, MUTEX_SHARED, 31)
}

pub fn c_pthread_mutexattr_getprotocol(attr: Ptr<PthreadMutexAttr>, protocol: Ptr<i32>) -> i32 {
    let mask = 3 << MUTEX_PROTOCOL_SHIFT;
    get_bits(attr, protocol, mask, MUTEX_PROTOCOL_SHIFT)
}

pub fn c_pthread_mutexattr_setprotocol(attr: Ptr<PthreadMutexAttr>, protocol: i32) -> i32 {
    if !matches!(protocol, 0..=2) {
        return libc::EINVAL;
    }
    let mask = 3 << MUTEX_PROTOCOL_SHIFT;
    set_bits(attr, protocol, mask, MUTEX_PROTOCOL_SHIFT)
}

// The priorities of SCHED_FIFO.
fn is_priority(priority: i32) -> bool {
    (1..=99).contains(&priority)
}

pub fn c_pthread_mutexattr_getprioceiling(attr: Ptr<PthreadMutexAttr>, ceiling: Ptr<i32>) -> i32 {
    get_bits(attr, ceiling.clone(), MUTEX_CEILING, MUTEX_CEILING_SHIFT);
    give(ceiling.clone(), ceiling.read().max(1))
}

pub fn c_pthread_mutexattr_setprioceiling(attr: Ptr<PthreadMutexAttr>, ceiling: i32) -> i32 {
    if !is_priority(ceiling) {
        return libc::EINVAL;
    }
    set_bits(attr, ceiling, MUTEX_CEILING, MUTEX_CEILING_SHIFT)
}

// PTHREAD_PRIO_PROTECT
fn has_ceiling(mutex: &Ptr<PthreadMutex>) -> bool {
    mutex.with(|mutex| mutex.kind >> MUTEX_PROTOCOL_SHIFT & 3 == 2)
}

pub fn c_pthread_mutex_getprioceiling(mutex: Ptr<PthreadMutex>, ceiling: Ptr<i32>) -> i32 {
    if !has_ceiling(&mutex) {
        return libc::EINVAL;
    }
    let kind = mutex.with(|mutex| mutex.kind);
    give(
        ceiling,
        ((kind & MUTEX_CEILING) >> MUTEX_CEILING_SHIFT).max(1),
    )
}

pub fn c_pthread_mutex_setprioceiling(mutex: Ptr<PthreadMutex>, new: i32, old: Ptr<i32>) -> i32 {
    if !has_ceiling(&mutex) || !is_priority(new) {
        return libc::EINVAL;
    }
    let locked = crate::c_pthread_mutex_lock(mutex.clone());
    if locked != 0 && locked != libc::EDEADLK {
        return locked;
    }
    if !old.is_null() {
        c_pthread_mutex_getprioceiling(mutex.clone(), old);
    }
    mutex.with_mut(|mutex| {
        mutex.kind = mutex.kind & !MUTEX_CEILING | new << MUTEX_CEILING_SHIFT;
    });
    if locked == 0 {
        crate::c_pthread_mutex_unlock(mutex);
    }
    0
}

#[cfg(target_os = "linux")]
pub fn c_pthread_mutexattr_getrobust(attr: Ptr<PthreadMutexAttr>, robust: Ptr<i32>) -> i32 {
    get_bits(attr, robust, crate::MUTEX_ROBUST, 30)
}

#[cfg(target_os = "linux")]
pub fn c_pthread_mutexattr_setrobust(attr: Ptr<PthreadMutexAttr>, robust: i32) -> i32 {
    if !matches!(robust, 0 | 1) {
        return libc::EINVAL;
    }
    set_bits(attr, robust, crate::MUTEX_ROBUST, 30)
}

pub fn c_pthread_rwlockattr_init(attr: Ptr<PthreadRwLockAttr>) -> i32 {
    attr.write(Default::default());
    0
}

pub fn c_pthread_rwlockattr_destroy(_attr: Ptr<PthreadRwLockAttr>) -> i32 {
    0
}

pub fn c_pthread_rwlockattr_getpshared(attr: Ptr<PthreadRwLockAttr>, shared: Ptr<i32>) -> i32 {
    give(shared, attr.with(|attr| attr.shared))
}

pub fn c_pthread_rwlockattr_setpshared(attr: Ptr<PthreadRwLockAttr>, shared: i32) -> i32 {
    set(matches!(shared, 0 | 1), || {
        attr.with_mut(|attr| attr.shared = shared)
    })
}

#[cfg(target_os = "linux")]
pub fn c_pthread_rwlockattr_getkind_np(attr: Ptr<PthreadRwLockAttr>, kind: Ptr<i32>) -> i32 {
    give(kind, attr.with(|attr| attr.kind))
}

/// A lock always prefers the threads that have waited the longest.
#[cfg(target_os = "linux")]
pub fn c_pthread_rwlockattr_setkind_np(attr: Ptr<PthreadRwLockAttr>, kind: i32) -> i32 {
    set(matches!(kind, 0..=2), || {
        attr.with_mut(|attr| attr.kind = kind)
    })
}

pub fn c_pthread_condattr_getpshared(attr: Ptr<PthreadCondAttr>, shared: Ptr<i32>) -> i32 {
    give(
        shared,
        attr.with(|attr| (attr.clock & CONDITION_SHARED != 0) as i32),
    )
}

pub fn c_pthread_condattr_setpshared(attr: Ptr<PthreadCondAttr>, shared: i32) -> i32 {
    set(matches!(shared, 0 | 1), || {
        attr.with_mut(|attr| {
            attr.clock = (attr.clock & !CONDITION_SHARED) | (shared * CONDITION_SHARED);
        })
    })
}

#[cfg(target_os = "linux")]
pub fn c_pthread_condattr_getclock(attr: Ptr<PthreadCondAttr>, clock: Ptr<i32>) -> i32 {
    give(clock, clock_of_condition(&attr))
}

/// Without the other attribute.
pub fn clock_of_condition(attr: &Ptr<PthreadCondAttr>) -> i32 {
    attr.with(|attr| attr.clock & !CONDITION_SHARED)
}

pub fn c_pthread_barrierattr_init(attr: Ptr<PthreadBarrierAttr>) -> i32 {
    attr.write(Default::default());
    0
}

pub fn c_pthread_barrierattr_destroy(_attr: Ptr<PthreadBarrierAttr>) -> i32 {
    0
}

pub fn c_pthread_barrierattr_getpshared(attr: Ptr<PthreadBarrierAttr>, shared: Ptr<i32>) -> i32 {
    give(shared, attr.with(|attr| attr.shared))
}

pub fn c_pthread_barrierattr_setpshared(attr: Ptr<PthreadBarrierAttr>, shared: i32) -> i32 {
    set(matches!(shared, 0 | 1), || {
        attr.with_mut(|attr| attr.shared = shared)
    })
}

// Which has no effect in glibc either.
static CONCURRENCY: AtomicI32 = AtomicI32::new(0);

pub fn c_pthread_getconcurrency() -> i32 {
    CONCURRENCY.load(Relaxed)
}

pub fn c_pthread_setconcurrency(level: i32) -> i32 {
    set(level >= 0, || CONCURRENCY.store(level, Relaxed))
}

#[cfg(target_os = "linux")]
mod scheduling {
    use crate::cancel::native_of;
    use crate::{PthreadAttr, Ptr};
    use std::cell::RefCell;

    crate::thread::runtime_static! {
        static DEFAULT: RefCell<PthreadAttr> = RefCell::default();
    }

    pub fn c_pthread_getattr_default_np(attr: Ptr<PthreadAttr>) -> i32 {
        attr.write(DEFAULT.with_borrow(Clone::clone));
        0
    }

    pub fn c_pthread_setattr_default_np(attr: Ptr<PthreadAttr>) -> i32 {
        let attr = attr.read();
        if attr.detached != 0 || attr.address.to_int() != 0 {
            return libc::EINVAL;
        }
        DEFAULT.with_borrow_mut(|default| *default = attr);
        0
    }

    pub fn c_pthread_attr_priority(attr: Ptr<PthreadAttr>, sets: bool, priority: Ptr<i32>) -> i32 {
        if !sets {
            priority.write(attr.with(|attr| attr.priority));
            return 0;
        }
        let (policy, new) = (attr.with(|attr| attr.policy), priority.read());
        // SAFETY: the functions have no conditions.
        let range =
            unsafe { libc::sched_get_priority_min(policy)..=libc::sched_get_priority_max(policy) };
        if !range.contains(&new) {
            return libc::EINVAL;
        }
        attr.with_mut(|attr| attr.priority = new);
        0
    }

    /// Calls the function with the thread of C.
    pub fn with_native_thread(id: u64, f: impl FnOnce(libc::pthread_t) -> i32) -> i32 {
        native_of(id).map_or(libc::ESRCH, f)
    }

    pub fn c_pthread_getcpuclockid(id: u64, clock: Ptr<i32>) -> i32 {
        let mut value = 0;
        let error = with_native_thread(id, |thread| unsafe {
            libc::pthread_getcpuclockid(thread, &mut value)
        });
        if error == 0 {
            clock.write(value);
        }
        error
    }

    pub fn c_pthread_setschedprio(id: u64, priority: i32) -> i32 {
        with_native_thread(id, |thread| unsafe {
            crate::c_api::pthread_setschedprio(thread, priority)
        })
    }

    /// pthread_setschedparam or pthread_getschedparam.
    pub fn schedule_thread(
        thread: libc::pthread_t,
        sets: bool,
        policy: &mut i32,
        priority: &mut i32,
    ) -> i32 {
        // SAFETY: the structure only consists of integers.
        unsafe {
            let mut param = std::mem::zeroed::<libc::sched_param>();
            param.sched_priority = *priority;
            if sets {
                return libc::pthread_setschedparam(thread, *policy, &param);
            }
            let error = libc::pthread_getschedparam(thread, policy, &mut param);
            *priority = param.sched_priority;
            error
        }
    }

    /// pthread_setaffinity_np or pthread_getaffinity_np.
    pub fn bind_thread(thread: libc::pthread_t, sets: bool, cpus: &mut [u8]) -> i32 {
        // SAFETY: the set has as many bytes, which the copy aligns.
        unsafe {
            let mut copy = vec![0_u64; cpus.len().div_ceil(8)];
            let pointer = copy.as_mut_ptr();
            std::ptr::copy_nonoverlapping(cpus.as_ptr(), pointer.cast(), cpus.len());
            if sets {
                return libc::pthread_setaffinity_np(thread, cpus.len(), pointer.cast());
            }
            let error = libc::pthread_getaffinity_np(thread, cpus.len(), pointer.cast());
            std::ptr::copy_nonoverlapping(pointer.cast(), cpus.as_mut_ptr(), cpus.len());
            error
        }
    }
}
#[cfg(target_os = "linux")]
pub use scheduling::*;

/// What the initializers of glibc for the kinds that aren't the default give.
pub fn mutex_of_kind(kind: i32) -> PthreadMutex {
    PthreadMutex {
        kind,
        ..PthreadMutex::default()
    }
}

pub fn rwlock_of_kind(_kind: i32) -> crate::PthreadRwLock {
    Default::default()
}

// The object is zero but for the number at the offset.
unsafe fn with_number<T>(offset: usize, number: i32) -> T {
    // SAFETY: the caller only uses it for the locks of C.
    unsafe {
        let mut lock = std::mem::zeroed::<T>();
        (&raw mut lock).byte_add(offset).cast::<i32>().write(number);
        lock
    }
}

// Where glibc has the kinds, for 64 bits.
pub fn unsafe_mutex_of_kind(kind: i32) -> libc::pthread_mutex_t {
    unsafe { with_number(16, kind) }
}

pub fn unsafe_rwlock_of_kind(kind: i32) -> libc::pthread_rwlock_t {
    unsafe { with_number(48, kind) }
}

/// The functions of the attributes for the unsafe model.
#[cfg(target_os = "linux")]
pub mod unsafe_attr {
    use libc::{c_int, c_void, cpu_set_t, pthread_attr_t, sigset_t};

    unsafe extern "C" {
        fn pthread_attr_setaffinity_np(
            attr: *mut pthread_attr_t,
            size: usize,
            cpus: *const cpu_set_t,
        ) -> c_int;
        fn pthread_attr_getaffinity_np(
            attr: *const pthread_attr_t,
            size: usize,
            cpus: *mut cpu_set_t,
        ) -> c_int;
        fn pthread_attr_setsigmask_np(attr: *mut pthread_attr_t, mask: *const sigset_t) -> c_int;
        fn pthread_attr_getsigmask_np(attr: *const pthread_attr_t, mask: *mut sigset_t) -> c_int;
    }

    /// # Safety
    ///
    /// Same contract as that of pthread_attr_setaffinity_np.
    pub unsafe fn affinity(
        attr: *mut pthread_attr_t,
        sets: bool,
        size: usize,
        cpus: *mut c_void,
    ) -> i32 {
        unsafe {
            if sets {
                pthread_attr_setaffinity_np(attr, size, cpus.cast())
            } else {
                pthread_attr_getaffinity_np(attr, size, cpus.cast())
            }
        }
    }

    /// # Safety
    ///
    /// The pointers have to be valid.
    pub unsafe fn mask(
        attr: *mut pthread_attr_t,
        sets: bool,
        has_mask: bool,
        bits: *mut u64,
    ) -> i32 {
        unsafe {
            let mut mask = std::mem::zeroed::<sigset_t>();
            let word = (&raw mut mask).cast::<u64>();
            if sets {
                word.write(*bits);
                let mask = if has_mask {
                    &raw const mask
                } else {
                    std::ptr::null()
                };
                pthread_attr_setsigmask_np(attr, mask);
                return 1;
            }
            let has_mask = pthread_attr_getsigmask_np(attr, &mut mask) == 0;
            *bits = word.read();
            has_mask as i32
        }
    }
}

/// pthread_sigqueue for a thread of the system.
#[cfg(target_os = "linux")]
pub fn queue_thread_signal(thread: libc::pthread_t, signal: i32, value: u64) -> i32 {
    unsafe extern "C" {
        fn pthread_sigqueue(
            thread: libc::pthread_t,
            signal: libc::c_int,
            value: libc::sigval,
        ) -> libc::c_int;
    }
    let value = libc::sigval {
        sival_ptr: value as *mut libc::c_void,
    };
    // SAFETY: the value is only passed on.
    unsafe { pthread_sigqueue(thread, signal, value) }
}

#[cfg(target_os = "linux")]
pub fn c_pthread_sigqueue(id: u64, signal: i32, value: u64) -> i32 {
    if id == crate::thread_id() {
        // SAFETY: the function has no requirements.
        return queue_thread_signal(unsafe { libc::pthread_self() }, signal, value);
    }
    match crate::cancel::native_of(id) {
        Some(thread) => queue_thread_signal(thread, signal, value),
        None => libc::ESRCH,
    }
}

// A bit that no set of signals has, as it is one of the C library itself.
const HAS_MASK: u64 = 1 << 32;

#[cfg(target_os = "linux")]
pub fn c_attr_sigmask(attr: Ptr<PthreadAttr>, sets: bool, has_mask: bool, mask: Ptr<u64>) -> i32 {
    if sets {
        let bits = if has_mask { mask.read() | HAS_MASK } else { 0 };
        attr.with_mut(|attr| attr.mask = bits);
        return 1;
    }
    let bits = attr.with(|attr| attr.mask);
    mask.write(bits & !HAS_MASK);
    (bits & HAS_MASK != 0) as i32
}

#[cfg(target_os = "linux")]
pub fn c_attr_affinity(attr: Ptr<PthreadAttr>, sets: bool, size: usize, cpus: AnyPtr) -> i32 {
    if sets {
        let copy = if cpus.is_null() || size == 0 {
            AnyPtr::default()
        } else {
            let copy = crate::c_malloc(size);
            copy.memcpy(&cpus, size);
            copy
        };
        let old = attr.with_mut(|attr| std::mem::replace(&mut attr.cpus, copy));
        crate::c_free(old);
        return 0;
    }
    let set = attr.with(|attr| attr.cpus.clone());
    let to = cpus.reinterpret_cast::<u8>();
    if set.is_null() {
        to.with_slice_mut(size, |to| to.fill(0xff));
        return 0;
    }
    let from = set.reinterpret_cast::<u8>();
    let count = from.len().min(size);
    let mut bytes = from.with_slice(count, <[u8]>::to_vec);
    bytes.resize(size, 0);
    to.with_slice_mut(size, |to| to.copy_from_slice(&bytes));
    0
}

// What the new thread does first.
#[cfg(target_os = "linux")]
pub(crate) fn apply_attributes(mask: u64, cpus: Option<Vec<u8>>) {
    // SAFETY: the sets are valid.
    unsafe {
        if mask & HAS_MASK != 0 {
            let mut set = std::mem::zeroed::<libc::sigset_t>();
            (&raw mut set).cast::<u64>().write(mask & !HAS_MASK);
            libc::pthread_sigmask(libc::SIG_SETMASK, &set, std::ptr::null_mut());
        }
        if let Some(mut cpus) = cpus {
            bind_thread(libc::pthread_self(), true, &mut cpus);
        }
    }
}

#[cfg(target_os = "linux")]
pub fn c_attr_set_address(attr: Ptr<PthreadAttr>, address: AnyPtr) -> i32 {
    attr.with_mut(|attr| attr.address = address);
    0
}

#[cfg(target_os = "linux")]
pub fn c_attr_address(attr: Ptr<PthreadAttr>, address: Ptr<AnyPtr>) -> i32 {
    address.write(attr.with(|attr| attr.address.clone()));
    0
}
