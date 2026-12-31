// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::any::Any;
use std::cell::{RefCell, UnsafeCell};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};

use crate::{notify_threads, run_thread_destructors, thread_id, wait_until};

struct ExitHandler(Box<dyn FnOnce()>);

// The handlers run in the thread that ends the program.
unsafe impl Send for ExitHandler {}

static EXIT_HANDLERS: Mutex<Vec<ExitHandler>> = Mutex::new(Vec::new());

thread_local! {
    static STATIC_VALUE: RefCell<Option<Box<dyn Any>>> = const { RefCell::new(None) };
}

/// Sets the initial value of the static object that is constructed next. That
/// of a static local variable depends on the variables of the function.
pub fn put_static_value<T: 'static>(value: T) {
    STATIC_VALUE.set(Some(Box::new(value)));
}

pub fn take_static_value<T: 'static>() -> T {
    let value = STATIC_VALUE.take().and_then(|value| value.downcast().ok());
    *value.expect("ub: a static object is used before its declaration")
}

/// Whether a static local variable is initialized. If its initializer throws,
/// the next call tries again.
pub struct StaticGuard {
    is_done: AtomicBool,
    // The thread that runs the initializer, or 0.
    thread: AtomicU64,
}

impl StaticGuard {
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Self {
        StaticGuard {
            is_done: AtomicBool::new(false),
            thread: AtomicU64::new(0),
        }
    }

    pub fn init(&self, init: impl FnOnce()) {
        if !self.is_done.load(Ordering::Acquire) {
            self.run(init, thread_id(), |ready| {
                wait_until(None, ready);
            });
        }
    }

    /// For the threads of the unsafe model, which don't take turns.
    pub fn init_unsafe(&self, init: impl FnOnce()) {
        if !self.is_done.load(Ordering::Acquire) {
            thread_local!(static THREAD: u8 = const { 0 });
            let thread = THREAD.with(|thread| (&raw const *thread).addr() as u64);
            self.run(init, thread, |ready| {
                while !ready() {
                    std::thread::yield_now();
                }
            });
        }
    }

    #[cold]
    fn run(&self, init: impl FnOnce(), thread: u64, wait: impl Fn(&mut dyn FnMut() -> bool)) {
        wait(&mut || {
            let start =
                self.thread
                    .compare_exchange(0, thread, Ordering::Acquire, Ordering::Acquire);
            start.map_or_else(|current| current == thread, |_| true)
        });
        struct End<'a>(&'a AtomicU64);
        impl Drop for End<'_> {
            fn drop(&mut self) {
                self.0.store(0, Ordering::Release);
                notify_threads();
            }
        }
        let _end = End(&self.thread);
        if !self.is_done.load(Ordering::Acquire) {
            init();
            self.is_done.store(true, Ordering::Release);
        }
    }
}

// A temporary that a reference with static storage is bound to, where the
// initializer of the reference runs in a function. It is never freed.
pub struct StaticTemporary<T: 'static>(&'static UnsafeCell<Option<T>>);

impl<T> Clone for StaticTemporary<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for StaticTemporary<T> {}

impl<T> StaticTemporary<T> {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self(Box::leak(Box::new(UnsafeCell::new(None))))
    }

    pub fn init(self, value: T) {
        let place = unsafe { &mut *self.0.get() };
        assert!(place.is_none(), "a temporary is made once");
        *place = Some(value);
    }

    /// # Safety
    /// No other reference to the temporary is in use.
    pub unsafe fn get_mut(self) -> &'static mut T {
        unsafe { (*self.0.get()).as_mut() }.expect("the temporary was made")
    }
}

impl<T> StaticTemporary<crate::Value<T>> {
    pub fn as_value(self) -> crate::Value<T> {
        unsafe { (*self.0.get()).clone() }.expect("the temporary was made")
    }
}

pub fn register_static_destructor(destructor: fn()) {
    register_exit_handler(Box::new(destructor));
}

// Like atexit. The handlers are called in reverse order, together with the
// destructors of the static objects.
pub fn register_exit_handler(handler: Box<dyn FnOnce()>) {
    EXIT_HANDLERS.lock().unwrap().push(ExitHandler(handler));
}

pub fn run_static_destructors() {
    loop {
        let handler = EXIT_HANDLERS.lock().unwrap().pop();
        match handler {
            Some(ExitHandler(handler)) => handler(),
            None => return,
        }
    }
}

static QUICK_EXIT_HANDLERS: Mutex<Vec<ExitHandler>> = Mutex::new(Vec::new());

// Like at_quick_exit.
pub fn register_quick_exit_handler(handler: Box<dyn FnOnce()>) {
    QUICK_EXIT_HANDLERS
        .lock()
        .unwrap()
        .push(ExitHandler(handler));
}

pub fn c_quick_exit(code: i32) -> ! {
    loop {
        let handler = QUICK_EXIT_HANDLERS.lock().unwrap().pop();
        match handler {
            Some(ExitHandler(handler)) => handler(),
            None => cpp2rust_quick_exit(code),
        }
    }
}

// Ends the program without destroying the static objects.
pub fn cpp2rust_quick_exit(code: i32) -> ! {
    unsafe { libc::_exit(code) }
}

static EXIT_STATUS: AtomicI32 = AtomicI32::new(0);

/// What the program exits with.
pub fn exit_status() -> i32 {
    EXIT_STATUS.load(Ordering::Relaxed)
}

pub fn cpp2rust_exit(code: i32) -> ! {
    EXIT_STATUS.store(code, Ordering::Relaxed);
    run_thread_destructors();
    run_static_destructors();
    std::process::exit(code)
}
