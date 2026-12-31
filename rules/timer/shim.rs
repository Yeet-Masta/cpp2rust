// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![cfg(target_os = "linux")]

use crate::{AnyPtr, FnPtr, Ptr, spawn_thread, with_foreign_errno, without_turn};
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed};
use std::sync::{Arc, Mutex, PoisonError};

// The functions of the C library, and those of timers that start threads, which
// are in terms of timerfd. The number of one of these has THREADED.
const THREADED: i64 = 1 << 40;

#[derive(Default)]
struct ThreadTimer {
    overrun: AtomicI32,
    is_deleted: AtomicBool,
}

static TIMERS: Mutex<BTreeMap<i32, Arc<ThreadTimer>>> = Mutex::new(BTreeMap::new());

fn with_timers<R>(f: impl FnOnce(&mut BTreeMap<i32, Arc<ThreadTimer>>) -> R) -> R {
    f(&mut TIMERS.lock().unwrap_or_else(PoisonError::into_inner))
}

fn descriptor_of(id: i64) -> Option<i32> {
    (id & THREADED != 0).then_some((id & !THREADED) as i32)
}

fn timer_of(id: i64) -> libc::timer_t {
    std::ptr::without_provenance_mut(id as usize)
}

/// Without an event if notify is negative. The functions set the errno of C.
pub fn new_timer(clock: i32, notify: i32, signal: i32, value: u64, thread: i32) -> i64 {
    let mut timer = std::ptr::null_mut::<c_void>();
    let mut event = unsafe { std::mem::zeroed::<libc::sigevent>() };
    event.sigev_notify = notify;
    event.sigev_signo = signal;
    event.sigev_value.sival_ptr = std::ptr::without_provenance_mut(value as usize);
    event.sigev_notify_thread_id = thread;
    let event = if notify < 0 {
        std::ptr::null_mut()
    } else {
        std::ptr::from_mut(&mut event)
    };
    match unsafe { libc::timer_create(clock, event, &mut timer) } {
        0 => timer.addr() as i64,
        _ => -1,
    }
}

// The timer and what its thread does.
fn new_thread_timer(clock: i32) -> Result<(i64, impl Fn() -> bool), i64> {
    let fd = unsafe { libc::timerfd_create(clock, libc::TFD_CLOEXEC) };
    if fd < 0 {
        return Err(-1);
    }
    let timer = Arc::<ThreadTimer>::default();
    with_timers(|timers| timers.insert(fd, timer.clone()));
    // Returns whether the function should be called again.
    let wait = move || {
        let mut count = 0_u64;
        while unsafe { libc::read(fd, (&raw mut count).cast(), 8) } != 8 {}
        if timer.is_deleted.load(Relaxed) {
            unsafe { libc::close(fd) };
            return false;
        }
        let overrun = i32::try_from(count - 1).unwrap_or(i32::MAX);
        timer.overrun.store(overrun, Relaxed);
        true
    };
    Ok((THREADED | i64::from(fd), wait))
}

pub fn delete_timer(id: i64) -> i32 {
    let Some(fd) = descriptor_of(id) else {
        return unsafe { libc::timer_delete(timer_of(id)) };
    };
    if let Some(timer) = with_timers(|timers| timers.remove(&fd)) {
        timer.is_deleted.store(true, Relaxed);
        // The thread wakes up and closes it.
        set_timer(id, 0, [0, 0, 0, 1]);
    }
    0
}

fn from_spec(time: &libc::itimerspec) -> [i64; 4] {
    let [interval, value] = [time.it_interval, time.it_value];
    [
        interval.tv_sec,
        interval.tv_nsec,
        value.tv_sec,
        value.tv_nsec,
    ]
}

/// Returns the old time and the result.
pub fn set_timer(id: i64, flags: i32, time: [i64; 4]) -> ([i64; 4], i32) {
    let spec = |tv_sec, tv_nsec| libc::timespec { tv_sec, tv_nsec };
    let new = libc::itimerspec {
        it_interval: spec(time[0], time[1]),
        it_value: spec(time[2], time[3]),
    };
    let mut old = unsafe { std::mem::zeroed() };
    let result = unsafe {
        match descriptor_of(id) {
            Some(fd) => libc::timerfd_settime(fd, flags, &new, &mut old),
            None => libc::timer_settime(timer_of(id), flags, &new, &mut old),
        }
    };
    (from_spec(&old), result)
}

pub fn time_of_timer(id: i64) -> ([i64; 4], i32) {
    let mut time = unsafe { std::mem::zeroed() };
    let result = unsafe {
        match descriptor_of(id) {
            Some(fd) => libc::timerfd_gettime(fd, &mut time),
            None => libc::timer_gettime(timer_of(id), &mut time),
        }
    };
    (from_spec(&time), result)
}

pub fn overrun_of_timer(id: i64) -> i32 {
    match descriptor_of(id) {
        Some(fd) => with_timers(|timers| timers.get(&fd).map_or(0, |t| t.overrun.load(Relaxed))),
        None => unsafe { libc::timer_getoverrun(timer_of(id)) },
    }
}

pub fn c_timer_create_thread(clock: i32, function: FnPtr<fn(AnyPtr)>, arg: AnyPtr) -> i64 {
    match with_foreign_errno(|| new_thread_timer(clock)) {
        Ok((id, wait)) => {
            spawn_thread(move || {
                while without_turn(&wait) {
                    function.call(arg.clone());
                }
            });
            id
        }
        Err(error) => error,
    }
}

pub fn c_timer_settime(id: i64, flags: i32, time: Ptr<i64>, old: Ptr<i64>) -> i32 {
    let time = std::array::from_fn(|i| time.offset(i).read());
    let (old_time, result) = with_foreign_errno(|| set_timer(id, flags, time));
    write_time(old_time, old);
    result
}

pub fn c_timer_gettime(id: i64, time: Ptr<i64>) -> i32 {
    let (value, result) = with_foreign_errno(|| time_of_timer(id));
    write_time(value, time);
    result
}

fn write_time(time: [i64; 4], to: Ptr<i64>) {
    for (i, time) in time.into_iter().enumerate() {
        to.offset(i).write(time);
    }
}

pub mod unsafe_timer {
    use std::ffi::c_void;

    /// # Safety
    /// The function can be called with the argument in another thread.
    pub unsafe fn create_thread(
        clock: i32,
        function: Option<unsafe fn(*mut c_void)>,
        arg: *mut c_void,
    ) -> i64 {
        match super::new_thread_timer(clock) {
            Ok((id, wait)) => {
                let arg = arg.expose_provenance();
                std::thread::spawn(move || {
                    let function = function.expect("ub: a timer without a function");
                    while wait() {
                        unsafe { function(std::ptr::with_exposed_provenance_mut(arg)) };
                    }
                });
                id
            }
            Err(error) => error,
        }
    }
}
