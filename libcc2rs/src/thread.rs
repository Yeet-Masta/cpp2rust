// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The threads of the refcount model. Its objects aren't thread-safe, so only
// one thread of the program runs at a time: the others wait for their turn. A
// thread gives its turn to the next when it waits for another, or for a system
// call that blocks. Since C++ has no data races, a program can't tell.

use std::any::Any;
use std::cell::{Cell, RefCell, UnsafeCell};
use std::collections::BTreeMap;
use std::os::unix::thread::JoinHandleExt;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, Once, PoisonError};
use std::time::{Duration, Instant};

use crate::cancel;
use crate::handlers::{self, VolatileAccess};

struct Turns {
    // Each thread that waits for its turn takes the next number.
    next: u64,
    current: u64,
    // Counts what a waiting thread may be waiting for.
    events: u64,
    next_id: u64,
}

static TURNS: Mutex<Turns> = Mutex::new(Turns {
    // The main thread has the turn from the start.
    next: 1,
    current: 0,
    events: 0,
    next_id: 2,
});
static CHANGED: Condvar = Condvar::new();

// Whether there has been more than one thread.
static THREADED: AtomicBool = AtomicBool::new(false);

const MAIN_THREAD: u64 = 1;

thread_local! {
    static THREAD_ID: Cell<u64> = const { Cell::new(MAIN_THREAD) };
    static HAS_TURN: Cell<bool> = const { Cell::new(true) };
    // Whether the thread runs the function of without_turn, so that a signal
    // handler can take a turn.
    static IS_BLOCKED: Cell<bool> = const { Cell::new(false) };
}

fn turns() -> MutexGuard<'static, Turns> {
    TURNS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether the program may have several threads.
pub fn is_threaded() -> bool {
    THREADED.load(Ordering::Relaxed)
}

fn wait_for_turn(mut turns: MutexGuard<'static, Turns>) {
    let number = turns.next;
    turns.next += 1;
    while turns.current != number {
        turns = CHANGED.wait(turns).unwrap_or_else(PoisonError::into_inner);
    }
    HAS_TURN.set(true);
}

fn end_turn(turns: &mut Turns) {
    HAS_TURN.set(false);
    turns.current += 1;
    CHANGED.notify_all();
}

/// The number of the thread of the program that runs, which isn't 0.
pub fn thread_id() -> u64 {
    THREAD_ID.get()
}

/// For a context, which another thread may switch to.
pub fn set_thread_id(id: u64) {
    THREAD_ID.set(id);
}

/// Lets the threads that wait for their turn run.
pub fn yield_turn() {
    if !is_threaded() {
        return;
    }
    let _no_handler = VolatileAccess::new();
    let mut turns = turns();
    if turns.next == turns.current + 1 {
        // Others may be about to wait for a turn.
        drop(turns);
        std::thread::yield_now();
        return;
    }
    end_turn(&mut turns);
    wait_for_turn(turns);
}

/// Runs f, which may block but not use the objects of the program, while other
/// threads run.
pub fn without_turn<R>(f: impl FnOnce() -> R) -> R {
    if !is_threaded() {
        return f();
    }
    end_if_cancelled();
    // A signal handler of the program takes a turn while f runs, and otherwise
    // waits for the end of this function.
    let no_handler = VolatileAccess::new();
    end_turn(&mut turns());
    IS_BLOCKED.set(true);
    while handlers::is_deferred() {
        run_handler_in_turn(|| {});
    }
    let result = f();
    IS_BLOCKED.set(false);
    wait_for_turn(turns());
    drop(no_handler);
    end_if_cancelled();
    result
}

/// Ends the thread, as pthread_testcancel does.
pub fn end_if_cancelled() {
    if cancel::take(thread_id()) {
        crate::c_pthread_exit(crate::AnyPtr::from_int(usize::MAX));
    }
}

/// Whether a signal handler can call run_handler_in_turn.
pub fn is_blocked() -> bool {
    IS_BLOCKED.get()
}

/// Runs a signal handler of the program that interrupts without_turn, and those
/// that had to wait.
pub fn run_handler_in_turn(handler: impl FnOnce()) {
    IS_BLOCKED.set(false);
    wait_for_turn(turns());
    handlers::with_handlers(handler);
    end_turn(&mut turns());
    IS_BLOCKED.set(true);
}

/// Forks the process. Only the thread that calls this runs in the child.
pub fn fork_process() -> i32 {
    let _no_handler = VolatileAccess::new();
    let mut turns = turns();
    let result = unsafe { libc::fork() };
    if result == 0 {
        turns.next = turns.current + 1;
        THREADED.store(false, Ordering::Relaxed);
    }
    result
}

/// Tells the threads that wait in wait_until that what they wait for may have
/// happened.
pub fn notify_threads() {
    if is_threaded() {
        let _no_handler = VolatileAccess::new();
        turns().events += 1;
        CHANGED.notify_all();
    }
}

// How often a thread that waits looks for signals, if there are handlers.
const SIGNAL_INTERVAL: Duration = Duration::from_millis(5);

/// Waits until the condition holds, and returns whether it does before the
/// deadline, if there is one.
pub fn wait_until(deadline: Option<Instant>, mut condition: impl FnMut() -> bool) -> bool {
    loop {
        if condition() {
            return true;
        }
        let remaining = || match deadline {
            Some(deadline) => deadline.checked_duration_since(Instant::now()),
            None => Some(Duration::MAX),
        };
        if remaining().is_none_or(|timeout| timeout.is_zero()) {
            return false;
        }
        // The handlers run when this is dropped.
        let _no_handler = VolatileAccess::new();
        let mut turns = turns();
        let events = turns.events;
        end_turn(&mut turns);
        while turns.events == events && !handlers::is_deferred() {
            let Some(mut timeout) = remaining().filter(|timeout| !timeout.is_zero()) else {
                break;
            };
            if handlers::are_used() {
                timeout = timeout.min(SIGNAL_INTERVAL);
            }
            turns = if timeout == Duration::MAX {
                CHANGED.wait(turns).unwrap_or_else(PoisonError::into_inner)
            } else {
                let result = CHANGED.wait_timeout(turns, timeout);
                result.unwrap_or_else(PoisonError::into_inner).0
            };
        }
        wait_for_turn(turns);
    }
}

// What pthread_exit unwinds the thread with.
struct ThreadExit;

/// Ends the thread that runs, after its destructors.
pub fn exit_thread() -> ! {
    resume_unwind(Box::new(ThreadExit))
}

/// Runs f, the main function of a thread, and returns its result, unless it
/// ends with exit_thread. A thread that panics ends the program.
pub fn run_thread<R>(f: impl FnOnce() -> R) -> Option<R> {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(result) => Some(result),
        Err(payload) if (*payload).is::<ThreadExit>() => None,
        Err(_) => std::process::exit(101),
    }
}

struct AssertSend<T>(T);

// SAFETY: the threads take turns, which orders their accesses.
unsafe impl<T> Send for AssertSend<T> {}

/// Starts a thread that runs f, and returns its number, or None if there can't
/// be another.
pub fn spawn_thread(f: impl FnOnce() + 'static) -> Option<u64> {
    spawn(f, None)
}

/// Runs f on another stack, as if it were in the thread with that number. The
/// thread that calls it has to wait.
pub fn spawn_context(f: impl FnOnce() + 'static, thread: u64) -> bool {
    spawn(f, Some(thread)).is_some()
}

fn spawn(f: impl FnOnce() + 'static, context_of: Option<u64>) -> Option<u64> {
    let id = context_of.unwrap_or_else(|| {
        let _no_handler = VolatileAccess::new();
        let mut turns = turns();
        turns.next_id += 1;
        turns.next_id - 1
    });
    if !is_threaded() {
        // This may be the first thread.
        cancel::register(thread_id(), unsafe { libc::pthread_self() });
    }
    THREADED.store(true, Ordering::Relaxed);
    let f = AssertSend(f);
    // The thread starts with this mask, as no handler can run in it before it
    // has its number.
    let set_mask = {
        // SAFETY: the sets are initialized by the functions.
        let mask = unsafe {
            let mut all = std::mem::zeroed();
            let mut old = std::mem::zeroed();
            libc::sigfillset(&mut all);
            libc::pthread_sigmask(libc::SIG_SETMASK, &all, &mut old);
            old
        };
        move || unsafe {
            libc::pthread_sigmask(libc::SIG_SETMASK, &mask, std::ptr::null_mut());
        }
    };
    let spawned = std::thread::Builder::new().spawn(move || {
        let f = f;
        THREAD_ID.set(id);
        HAS_TURN.set(false);
        let no_handler = VolatileAccess::new();
        set_mask();
        wait_for_turn(turns());
        drop(no_handler);
        (f.0)();
        if context_of.is_none() {
            run_thread_destructors();
            destroy_thread_objects(id);
            cancel::unregister(id);
        }
        let _no_handler = VolatileAccess::new();
        let mut turns = turns();
        turns.events += 1;
        end_turn(&mut turns);
    });
    set_mask();
    // The thread doesn't have the turn yet.
    let thread = spawned.ok()?;
    if context_of.is_none() {
        cancel::register(id, thread.as_pthread_t() as libc::pthread_t);
    }
    Some(id)
}

/// A static object that the threads of the program share, constructed when it
/// is used first. See shared_static!.
pub struct SharedStatic<T: 'static> {
    init: fn() -> T,
    value: UnsafeCell<Option<Box<T>>>,
    // The thread that constructs it, or 0.
    initializing: UnsafeCell<u64>,
}

// SAFETY: only the thread that has the turn uses the object.
unsafe impl<T> Sync for SharedStatic<T> {}

impl<T: 'static> SharedStatic<T> {
    pub const fn new(init: fn() -> T) -> Self {
        SharedStatic {
            init,
            value: UnsafeCell::new(None),
            initializing: UnsafeCell::new(0),
        }
    }

    #[inline]
    pub fn with<R>(&'static self, f: impl FnOnce(&T) -> R) -> R {
        f(self.get())
    }

    // The object, which the thread uses while it has the turn.
    fn get(&'static self) -> &'static T {
        assert!(HAS_TURN.get(), "a thread uses an object out of its turn");
        if unsafe { (*self.value.get()).is_none() } {
            self.initialize();
        }
        unsafe { (*self.value.get()).as_ref().unwrap_unchecked() }
    }
}

impl<T: 'static> SharedStatic<T> {
    #[cold]
    fn initialize(&'static self) {
        // Other threads run while the initializer waits for something.
        let is_ready = || unsafe {
            (*self.value.get()).is_some() || [0, thread_id()].contains(&*self.initializing.get())
        };
        if !is_ready() {
            wait_until(None, is_ready);
        }
        if unsafe { (*self.value.get()).is_some() } {
            return;
        }
        unsafe { *self.initializing.get() = thread_id() };
        // If the initializer throws, the next use calls it again.
        struct End(*mut u64);
        impl Drop for End {
            fn drop(&mut self) {
                unsafe { *self.0 = 0 };
                notify_threads();
            }
        }
        let _end = End(self.initializing.get());
        let value = Box::new((self.init)());
        unsafe { *self.value.get() = Some(value) };
    }
}

impl<T: 'static> SharedStatic<RefCell<T>> {
    pub fn with_borrow<R>(&'static self, f: impl FnOnce(&T) -> R) -> R {
        self.with(|value| f(&value.borrow()))
    }

    pub fn with_borrow_mut<R>(&'static self, f: impl FnOnce(&mut T) -> R) -> R {
        self.with(|value| f(&mut value.borrow_mut()))
    }

    pub fn take(&'static self) -> T
    where
        T: Default,
    {
        self.with(RefCell::take)
    }
}

type ThreadObjects = BTreeMap<(u64, usize), Box<dyn Any>>;

static THREAD_OBJECTS: SharedStatic<UnsafeCell<ThreadObjects>> =
    SharedStatic::new(UnsafeCell::default);

fn with_thread_objects<R>(f: impl FnOnce(&mut ThreadObjects) -> R) -> R {
    // SAFETY: f doesn't call this function.
    THREAD_OBJECTS.with(|objects| f(unsafe { &mut *objects.get() }))
}

fn destroy_thread_objects(id: u64) {
    loop {
        // The destructor of an object may use another.
        let object = with_thread_objects(|objects| {
            let key = *objects.range((id, 0)..=(id, usize::MAX)).next_back()?.0;
            objects.remove(&key)
        });
        if object.is_none() {
            return;
        }
    }
}

/// A thread_local object of the program, which is destroyed while the thread
/// has the turn. See thread_static!.
pub struct ThreadStatic<T: 'static> {
    init: fn() -> T,
    // A static of a type without a size may have the address of another.
    _address: u8,
}

impl<T: 'static> ThreadStatic<T> {
    pub const fn new(init: fn() -> T) -> Self {
        ThreadStatic { init, _address: 0 }
    }

    pub fn with<R>(&'static self, f: impl FnOnce(&T) -> R) -> R {
        let key = (thread_id(), self as *const Self as usize);
        let find = || {
            with_thread_objects(|objects| {
                objects.get(&key).map(|object| {
                    let object: *const dyn Any = &**object;
                    object.cast::<T>()
                })
            })
        };
        let object = find().unwrap_or_else(|| {
            let value = Box::new((self.init)());
            with_thread_objects(|objects| objects.insert(key, value));
            find().unwrap()
        });
        // SAFETY: the object is in a box until the thread ends.
        f(unsafe { &*object })
    }
}

/// Like thread_local!, but the threads share the objects.
#[macro_export]
macro_rules! shared_static {
    ($($(#[$attr:meta])* $vis:vis static $name:ident: $type:ty = $init:expr);* $(;)?) => {
        $($(#[$attr])* $vis static $name: $crate::SharedStatic<$type> =
            $crate::SharedStatic::new(|| $init);)*
    };
}

/// Like thread_local!, for objects that are used by the destructors of others.
#[macro_export]
macro_rules! thread_static {
    ($($(#[$attr:meta])* $vis:vis static $name:ident: $type:ty = $init:expr);* $(;)?) => {
        $($(#[$attr])* $vis static $name: $crate::ThreadStatic<$type> =
            $crate::ThreadStatic::new(|| $init);)*
    };
}

thread_local! {
    static THREAD_DESTRUCTORS: RefCell<Vec<Box<dyn FnOnce()>>> = const { RefCell::new(Vec::new()) };
    static LAZY_THREAD_LOCALS: RefCell<BTreeMap<usize, Box<dyn Any>>> =
        const { RefCell::new(BTreeMap::new()) };
}

/// Registers a function that destroys a thread_local object.
pub fn register_thread_destructor(destructor: fn()) {
    register_thread_handler(Box::new(destructor));
}

// Like register_exit_handler, but the handler is called when the thread ends.
pub fn register_thread_handler(handler: Box<dyn FnOnce()>) {
    THREAD_DESTRUCTORS.with_borrow_mut(|handlers| handlers.push(handler));
}

/// Destroys the thread_local objects of the thread, in reverse order.
pub fn run_thread_destructors() {
    while let Some(destructor) = THREAD_DESTRUCTORS.with_borrow_mut(Vec::pop) {
        destructor();
    }
}

/// A static object of the unsafe model that is constructed when it is used
/// first, while the other threads that use it wait.
pub struct LazyStatic<T> {
    // None if the value is a constant.
    init: Option<fn() -> T>,
    once: Once,
    value: Option<T>,
}

impl<T> LazyStatic<T> {
    pub const fn new(init: fn() -> T) -> Self {
        LazyStatic {
            init: Some(init),
            once: Once::new(),
            value: None,
        }
    }

    pub const fn constant(value: T) -> Self {
        LazyStatic {
            init: None,
            once: Once::new(),
            value: Some(value),
        }
    }

    /// # Safety
    ///
    /// The pointer is to a static, and there are no data races.
    #[allow(clippy::mut_from_ref)]
    pub unsafe fn get<'a>(this: *mut Self) -> &'a mut T {
        unsafe {
            if let Some(init) = (*this).init {
                let once = &(*this).once;
                once.call_once(|| (&raw mut (*this).value).write(Some(init())));
            }
            let value = &mut (*this).value;
            value.as_mut().unwrap_unchecked()
        }
    }
}

/// Like LazyStatic, for an object that is too large for the stack. It is
/// initialized in memory that was allocated for it, whose bytes are zeros.
pub struct LargeStatic<T> {
    init: unsafe fn(*mut T),
    once: Once,
    object: *mut T,
}

impl<T> LargeStatic<T> {
    pub const fn new(init: unsafe fn(*mut T)) -> Self {
        LargeStatic {
            init,
            once: Once::new(),
            object: std::ptr::null_mut(),
        }
    }

    /// # Safety
    ///
    /// See [`LazyStatic::get`].
    #[allow(clippy::mut_from_ref)]
    pub unsafe fn get<'a>(this: *mut Self) -> &'a mut T {
        unsafe {
            let once = &(*this).once;
            once.call_once(|| {
                let layout = std::alloc::Layout::new::<T>();
                let object = std::alloc::alloc_zeroed(layout).cast::<T>();
                if object.is_null() {
                    std::alloc::handle_alloc_error(layout);
                }
                ((*this).init)(object);
                (&raw mut (*this).object).write(object);
            });
            &mut *(*this).object
        }
    }
}

/// The types of static objects that are constructed when they are used first.
pub trait Lazy {
    type Object;

    /// # Safety
    ///
    /// See [`LazyStatic::get`].
    unsafe fn get_object<'a>(this: *mut Self) -> &'a mut Self::Object;
}

impl<T> Lazy for LazyStatic<T> {
    type Object = T;

    unsafe fn get_object<'a>(this: *mut Self) -> &'a mut T {
        unsafe { Self::get(this) }
    }
}

impl<T> Lazy for LargeStatic<T> {
    type Object = T;

    unsafe fn get_object<'a>(this: *mut Self) -> &'a mut T {
        unsafe { Self::get(this) }
    }
}

impl<T> Lazy for std::cell::LazyCell<T> {
    type Object = T;

    unsafe fn get_object<'a>(this: *mut Self) -> &'a mut T {
        unsafe { Self::force_mut(&mut *this) }
    }
}

/// An array of another file, which may be a constant table or not.
///
/// # Safety
///
/// See [`LazyStatic::get`].
pub unsafe fn get_lazy<'a, L: Lazy>(this: *mut L) -> &'a mut L::Object {
    unsafe { L::get_object(this) }
}

/// Like LazyStatic, for an object that each thread has its own of.
pub struct LazyThreadLocal<T> {
    init: fn() -> T,
}

impl<T: 'static> LazyThreadLocal<T> {
    pub const fn new(init: fn() -> T) -> Self {
        LazyThreadLocal { init }
    }

    /// # Safety
    ///
    /// The pointer is to a static, and the reference is not used after the
    /// thread ends.
    pub unsafe fn get<'a>(this: *mut Self) -> &'a mut T {
        let find = || {
            LAZY_THREAD_LOCALS.with_borrow_mut(|objects| {
                let object: *mut dyn Any = &mut **objects.get_mut(&this.addr())?;
                Some(object.cast::<T>())
            })
        };
        let object = find().unwrap_or_else(|| {
            let value = Box::new(unsafe { ((*this).init)() });
            LAZY_THREAD_LOCALS.with_borrow_mut(|objects| objects.insert(this.addr(), value));
            find().unwrap()
        });
        unsafe { &mut *object }
    }
}

// The static objects of the runtime. The tests of the runtime run in threads
// that don't take turns.
#[cfg(not(test))]
macro_rules! runtime_static {
    ($($tokens:tt)*) => { $crate::shared_static! { $($tokens)* } };
}
#[cfg(test)]
macro_rules! runtime_static {
    ($($tokens:tt)*) => { thread_local! { $($tokens)* } };
}
pub(crate) use runtime_static;
