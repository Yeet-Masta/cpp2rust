// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use crate::FnPtr;

const SIGNALS: usize = 65;
// Those that aren't functions.
const DEFAULT: usize = libc::SIG_DFL;
const IGNORE: usize = libc::SIG_IGN;

// The functions of the program, which don't have the ABI of C, for run_handler.
static HANDLERS: [AtomicUsize; SIGNALS] = [const { AtomicUsize::new(DEFAULT) }; SIGNALS];

extern "C" fn run_handler(signal: i32) {
    let handler = HANDLERS[signal as usize].load(SeqCst);
    if handler != DEFAULT && handler != IGNORE {
        unsafe { std::mem::transmute::<usize, unsafe fn(i32)>(handler)(signal) };
    }
}

/// # Safety
/// The handler only does what a signal handler may do.
pub unsafe fn set_signal_handler_unsafe(
    signal: i32,
    handler: Option<unsafe fn(i32)>,
) -> Option<unsafe fn(i32)> {
    let handler: usize = unsafe { std::mem::transmute(handler) };
    let run = run_handler as extern "C" fn(i32) as usize;
    let previous = set_handler(signal, handler, run, |new| {
        HANDLERS[signal as usize].swap(new, SeqCst)
    });
    unsafe { std::mem::transmute(previous) }
}

// Installs run for a handler that is a function. Returns the previous one.
fn set_handler(signal: i32, handler: usize, run: usize, swap: impl Fn(usize) -> usize) -> usize {
    if !(1..SIGNALS as i32).contains(&signal) {
        // Sets errno.
        return unsafe { libc::signal(signal, DEFAULT) };
    }
    let is_function = handler != DEFAULT && handler != IGNORE;
    let old = if is_function { swap(handler) } else { DEFAULT };
    let previous = unsafe { libc::signal(signal, if is_function { run } else { handler }) };
    if previous == libc::SIG_ERR && is_function {
        swap(old);
    }
    if previous != run {
        previous
    } else if is_function {
        old
    } else {
        swap(DEFAULT)
    }
}

type Handler = FnPtr<fn(i32)>;

thread_local! {
    static FUNCTIONS: RefCell<HashMap<i32, Handler>> = RefCell::default();
}

// Runs in the thread that set the handler, whose objects it can access. As in
// any signal handler, it is an error to access one that is being written.
extern "C" fn run_function(signal: i32) {
    let handler = FUNCTIONS.with(|functions| functions.borrow().get(&signal).cloned());
    if let Some(handler) = handler {
        handler.call(signal);
    }
}

pub fn set_signal_handler(signal: i32, handler: Handler) -> Handler {
    let run = run_function as extern "C" fn(i32) as usize;
    let old = FUNCTIONS.with(|functions| functions.borrow().get(&signal).cloned());
    let address = handler.to_int();
    let previous = set_handler(signal, address, run, |new| {
        // No signal is handled while the table is written.
        let _blocked = BlockedSignals::new();
        FUNCTIONS.with(|functions| {
            let mut functions = functions.borrow_mut();
            let function = if new == address {
                handler.clone()
            } else {
                old.clone().unwrap_or_else(FnPtr::null)
            };
            functions
                .insert(signal, function)
                .map_or(DEFAULT, |function| function.to_int())
        })
    });
    match old {
        Some(old) if old.to_int() == previous => old,
        _ => FnPtr::from_int(previous),
    }
}

struct BlockedSignals(libc::sigset_t);

impl BlockedSignals {
    fn new() -> Self {
        unsafe {
            let mut all = std::mem::zeroed();
            let mut old = std::mem::zeroed();
            libc::sigfillset(&mut all);
            libc::pthread_sigmask(libc::SIG_BLOCK, &all, &mut old);
            BlockedSignals(old)
        }
    }
}

impl Drop for BlockedSignals {
    fn drop(&mut self) {
        unsafe { libc::pthread_sigmask(libc::SIG_SETMASK, &self.0, std::ptr::null_mut()) };
    }
}

pub fn raise_signal(signal: i32) -> i32 {
    unsafe { libc::raise(signal) }
}

pub fn send_signal(process: libc::pid_t, signal: i32) -> i32 {
    unsafe { libc::kill(process, signal) }
}

// A signal ends these.
unsafe extern "C" {
    pub safe fn sleep(seconds: u32) -> u32;
    pub safe fn alarm(seconds: u32) -> u32;
    pub safe fn pause() -> i32;
}
