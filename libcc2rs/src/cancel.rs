// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The cancellation of threads, for both models. A thread that is cancelled
// leaves its functions like one that calls pthread_exit, at the next function
// that may block. If it is in such a function, signals interrupt it until it
// notices.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard, Once, PoisonError};
use std::time::Duration;

struct Thread {
    native: libc::pthread_t,
    is_requested: bool,
    is_disabled: bool,
    // The condition variable that it waits for in the unsafe model, or 0.
    condition: usize,
}

impl Thread {
    fn is_pending(&self) -> bool {
        self.is_requested && !self.is_disabled
    }
}

static THREADS: Mutex<BTreeMap<u64, Thread>> = Mutex::new(BTreeMap::new());
static ARE_USED: AtomicBool = AtomicBool::new(false);

fn threads() -> MutexGuard<'static, BTreeMap<u64, Thread>> {
    THREADS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn register(id: u64, native: libc::pthread_t) {
    threads().entry(id).or_insert(Thread {
        native,
        is_requested: false,
        is_disabled: false,
        condition: 0,
    });
}

pub(crate) fn unregister(id: u64) {
    threads().remove(&id);
}

#[cfg(target_os = "linux")]
pub(crate) fn native_of(id: u64) -> Option<libc::pthread_t> {
    if id == crate::thread_id() {
        // It may be the only one, which isn't registered.
        return Some(unsafe { libc::pthread_self() });
    }
    threads().get(&id).map(|thread| thread.native)
}

pub(crate) fn send_signal(id: u64, signal: i32) -> i32 {
    let threads = threads();
    let Some(native) = threads.get(&id).map(|thread| thread.native) else {
        return 0;
    };
    if unsafe { libc::pthread_self() } == native {
        // The handler runs now.
        drop(threads);
        return unsafe { libc::pthread_kill(native, signal) };
    }
    unsafe { libc::pthread_kill(native, signal) }
}

pub(crate) fn is_pending(id: u64) -> bool {
    ARE_USED.load(Relaxed) && threads().get(&id).is_some_and(Thread::is_pending)
}

/// Whether the thread has to end now, which can happen only once.
pub(crate) fn take(id: u64) -> bool {
    let is_pending = is_pending(id);
    if is_pending {
        disable(id, true);
    }
    is_pending
}

/// Returns whether it was disabled.
pub(crate) fn disable(id: u64, is_disabled: bool) -> bool {
    threads()
        .get_mut(&id)
        .is_some_and(|thread| std::mem::replace(&mut thread.is_disabled, is_disabled))
}

pub(crate) fn set_condition(id: u64, condition: usize) {
    if let Some(thread) = threads().get_mut(&id) {
        thread.condition = condition;
    }
}

#[cfg(target_os = "linux")]
fn interruption() -> i32 {
    libc::SIGRTMAX()
}

#[cfg(not(target_os = "linux"))]
fn interruption() -> i32 {
    libc::SIGURG
}

extern "C" fn interrupt(_signal: i32) {}

pub(crate) fn request(id: u64) {
    static HANDLER: Once = Once::new();
    HANDLER.call_once(|| unsafe {
        // Without SA_RESTART.
        let mut action = std::mem::zeroed::<libc::sigaction>();
        action.sa_sigaction = interrupt as extern "C" fn(i32) as usize;
        libc::sigaction(interruption(), &action, std::ptr::null_mut());
    });
    ARE_USED.store(true, Relaxed);
    match threads().get_mut(&id) {
        Some(thread) if !thread.is_requested => thread.is_requested = true,
        _ => return,
    }
    // The first signal may arrive just before the function blocks.
    let interrupt_all = move || {
        loop {
            match threads().get(&id) {
                None => return,
                Some(thread) if thread.is_pending() => unsafe {
                    libc::pthread_kill(thread.native, interruption());
                    if thread.condition != 0 {
                        libc::pthread_cond_broadcast(thread.condition as *mut _);
                    }
                },
                Some(_) => {}
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    std::thread::Builder::new()
        .spawn(interrupt_all)
        .expect("a thread for pthread_cancel");
}
