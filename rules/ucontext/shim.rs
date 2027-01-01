// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![cfg(target_os = "linux")]

// The user contexts. In the refcount model each has a thread of its own, which
// waits until the program switches to it, so it can't return a second time from
// getcontext.

use crate::{
    AnyPtr, FnPtr, Ptr, notify_threads, set_thread_id, spawn_context, thread_id, wait_until,
};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

#[derive(Default)]
struct Context {
    // The thread that the program sees, if the context runs.
    thread: Option<u64>,
    // The number of the last switch from it or getcontext in it.
    point: u32,
    // The one that it waits in, or 0.
    waits_at: u32,
    start: Option<Box<dyn FnOnce()>>,
}

crate::thread::runtime_static! {
    static CONTEXTS: RefCell<BTreeMap<u32, Context>> = RefCell::default();
}

thread_local! {
    static CURRENT: Cell<u32> = const { Cell::new(0) };
}

// The integer that a ucontext_t keeps, which isn't 0.
fn place(context: u32, point: u32) -> u64 {
    u64::from(context) << 32 | u64::from(point)
}

fn add(context: Context) -> u32 {
    CONTEXTS.with_borrow_mut(|contexts| {
        let id = contexts.last_key_value().map_or(1, |(last, _)| last + 1);
        contexts.insert(id, context);
        id
    })
}

fn current() -> u32 {
    if CURRENT.get() == 0 {
        CURRENT.set(add(Context {
            thread: Some(thread_id()),
            ..Context::default()
        }));
    }
    CURRENT.get()
}

fn next_point() -> u64 {
    let id = current();
    CONTEXTS.with_borrow_mut(|contexts| {
        let context = contexts.get_mut(&id).unwrap();
        context.point += 1;
        place(id, context.point)
    })
}

pub fn c_save_context(_context: AnyPtr) -> u64 {
    next_point()
}

/// The program goes on at the place that entry(arg) returns.
pub fn c_make_context(_context: AnyPtr, entry: FnPtr<fn(AnyPtr) -> u64>, arg: AnyPtr) -> u64 {
    let start = move || {
        let next = entry.call(arg);
        let id = CURRENT.get();
        CONTEXTS.with_borrow_mut(|contexts| contexts.remove(&id));
        activate(next, thread_id());
    };
    let id = add(Context {
        start: Some(Box::new(start)),
        ..Context::default()
    });
    place(id, 0)
}

// Lets the context at the place run, as the thread.
fn activate(to: u64, thread: u64) {
    let (id, point) = ((to >> 32) as u32, to as u32);
    let start = CONTEXTS.with_borrow_mut(|contexts| {
        let context = contexts.get_mut(&id).expect("ub: the context has ended");
        assert!(
            context.thread.is_none() && context.waits_at == point,
            "a context can't return from getcontext again"
        );
        context.thread = Some(thread);
        context.start.take()
    });
    if let Some(start) = start {
        let run = move || {
            CURRENT.set(id);
            start();
        };
        assert!(spawn_context(run, thread), "there can't be another context");
    }
    notify_threads();
}

/// Changes `from`, unless it is null, to the place of the context that this
/// leaves.
pub fn c_switch_context(_old: AnyPtr, _new: AnyPtr, from: Ptr<u64>, to: u64) -> i32 {
    let point = next_point();
    if !from.is_null() {
        from.write(point);
    }
    let id = current();
    CONTEXTS.with_borrow_mut(|contexts| {
        let context = contexts.get_mut(&id).unwrap();
        context.thread = None;
        context.waits_at = point as u32;
    });
    activate(to, thread_id());
    let thread = || CONTEXTS.with_borrow(|contexts| contexts[&id].thread);
    wait_until(None, || thread().is_some());
    set_thread_id(thread().unwrap());
    0
}

/// The functions of the C library.
pub mod unsafe_context {
    use std::ffi::{c_int, c_void};

    unsafe extern "C" {
        fn getcontext(context: *mut c_void) -> c_int;
        fn setcontext(context: *const c_void) -> c_int;
        fn swapcontext(old: *mut c_void, new: *const c_void) -> c_int;
        fn makecontext(context: *mut c_void, f: extern "C" fn(), argc: c_int, ...);
    }

    /// # Safety
    /// Same contract as C's `getcontext`.
    pub unsafe fn save(context: *mut c_void) -> u64 {
        unsafe { getcontext(context) };
        1
    }

    // The arguments of makecontext are integers of 32 bits.
    extern "C" fn run(entry: u32, high: u32, arg: u32, arg_high: u32) {
        let join = |low: u32, high: u32| u64::from(high) << 32 | u64::from(low);
        let arg = std::ptr::with_exposed_provenance_mut(join(arg, arg_high) as usize);
        // SAFETY: make passes the function.
        unsafe {
            let entry = std::ptr::with_exposed_provenance::<c_void>(join(entry, high) as usize);
            let entry = std::mem::transmute::<*const c_void, unsafe fn(*mut c_void) -> u64>(entry);
            entry(arg);
        }
    }

    /// # Safety
    /// Same contract as C's `makecontext`, which reads the link of the context.
    pub unsafe fn make(
        context: *mut c_void,
        entry: Option<unsafe fn(*mut c_void) -> u64>,
        arg: *mut c_void,
    ) -> u64 {
        let entry = (entry.unwrap() as *const c_void).expose_provenance() as u64;
        let arg = arg.expose_provenance() as u64;
        unsafe {
            let run =
                std::mem::transmute::<extern "C" fn(u32, u32, u32, u32), extern "C" fn()>(run);
            makecontext(
                context,
                run,
                4,
                entry as u32,
                (entry >> 32) as u32,
                arg as u32,
                (arg >> 32) as u32,
            );
        }
        1
    }

    /// # Safety
    /// Same contract as C's `swapcontext`, or as `setcontext` if old is null.
    pub unsafe fn switch(old: *mut c_void, new: *const c_void, from: *mut u64, _to: u64) -> i32 {
        unsafe {
            if old.is_null() {
                return setcontext(new);
            }
            *from = 1;
            swapcontext(old, new)
        }
    }
}
