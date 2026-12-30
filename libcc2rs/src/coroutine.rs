// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// C++ coroutines.
//
// The body of a coroutine is an async block, whose state is the frame of the
// coroutine: its variables, which are destroyed when the block is dropped. A
// handle is a pointer to a Coroutine, which has the block, and resuming it polls
// the block. The promise and the copies of the parameters are objects of the
// heap that the block owns.
//
// The function await_suspend of an awaiter may resume or destroy the coroutine
// that is being suspended. So it isn't called by the block, but by resume(),
// after the block has returned Poll::Pending.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::future::Future;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::pin::Pin;
use std::sync::Mutex;
use std::task::{Context, Poll, Waker};
use std::thread::LocalKey;

use crate::exception::{Caught, Flow, catch_payload, poll_try};
use crate::rc::Ptr;
use crate::reinterpret::ByteRepr;
use crate::void::AnyPtr;

type Body = Pin<Box<dyn Future<Output = ()>>>;
type Payload = Box<dyn Any + Send>;

pub struct Coroutine<H> {
    // None while it runs.
    body: Option<Body>,
    promise: H,
    // The key of the coroutine, which outlives the promise.
    address: usize,
    // Whether it is suspended at its final suspend point.
    done: bool,
    // The one of std::noop_coroutine.
    noop: bool,
}

/// The address of a coroutine, as a void * of either model.
pub trait Handle: Clone + 'static {
    /// The one of a coroutine that isn't running yet.
    fn create(promise: Self) -> Self;
    /// The one of the coroutine that has the promise.
    fn from_promise(promise: Self) -> Self;
    fn noop() -> Self;
    fn with<R>(&self, f: impl FnOnce(&mut Coroutine<Self>) -> R) -> R;
    fn free(&self);
    fn next_step() -> &'static LocalKey<Cell<Option<Step<Self>>>>;
}

/// What a coroutine that was suspended does next.
pub enum Resumption<H> {
    Suspend,
    Resume,
    Transfer(H),
}

impl<H> Resumption<H> {
    /// For an await_suspend that returns whether the coroutine is suspended.
    pub fn suspend_if(suspend: bool) -> Self {
        if suspend {
            Resumption::Suspend
        } else {
            Resumption::Resume
        }
    }
}

/// What resume() does after the block was suspended.
pub enum Step<H> {
    Suspend {
        // The function that calls await_suspend, in the block.
        function: *mut (),
        call: unsafe fn(*mut ()) -> Resumption<H>,
        last: bool,
    },
    Unwind(Payload),
}

thread_local! {
    static NEXT_STEP: Cell<Option<Step<AnyPtr>>> = const { Cell::new(None) };
    static NEXT_STEP_UNSAFE: Cell<Option<Step<*mut c_void>>> = const { Cell::new(None) };
    // The exception that await_suspend threw, which the block throws.
    static THROWN: Cell<Option<Payload>> = const { Cell::new(None) };
}

crate::thread::runtime_static! {
    static COROUTINES: RefCell<BTreeMap<usize, Ptr<Coroutine<AnyPtr>>>> =
        const { RefCell::new(BTreeMap::new()) };
    static NOOP: AnyPtr = Ptr::alloc(noop_coroutine(AnyPtr::default())).to_any();
}

// By the addresses of the promises.
static COROUTINES_UNSAFE: Mutex<BTreeMap<usize, usize>> = Mutex::new(BTreeMap::new());

fn noop_coroutine<H>(promise: H) -> Coroutine<H> {
    Coroutine {
        body: None,
        promise,
        address: 0,
        done: false,
        noop: true,
    }
}

impl<H: 'static> ByteRepr for Coroutine<H> {
    // Its address may be read.
    fn byte_size() -> usize {
        size_of::<Self>()
    }
}

impl Handle for AnyPtr {
    fn create(promise: Self) -> Self {
        let address = promise.to_int();
        let coroutine = Ptr::alloc(Coroutine {
            body: None,
            promise,
            address,
            done: false,
            noop: false,
        });
        COROUTINES.with(|coroutines| coroutines.borrow_mut().insert(address, coroutine.clone()));
        coroutine.to_any()
    }

    fn from_promise(promise: Self) -> Self {
        COROUTINES.with(|coroutines| {
            coroutines
                .borrow()
                .get(&promise.to_int())
                .expect("ub: not the promise of a coroutine")
                .to_any()
        })
    }

    fn noop() -> Self {
        NOOP.with(AnyPtr::clone)
    }

    fn with<R>(&self, f: impl FnOnce(&mut Coroutine<Self>) -> R) -> R {
        self.reinterpret_cast::<Coroutine<Self>>().with_mut(f)
    }

    fn free(&self) {
        let address = self.with(|coroutine| coroutine.address);
        COROUTINES.with(|coroutines| coroutines.borrow_mut().remove(&address));
        self.reinterpret_cast::<Coroutine<Self>>().delete();
    }

    fn next_step() -> &'static LocalKey<Cell<Option<Step<Self>>>> {
        &NEXT_STEP
    }
}

impl Handle for *mut c_void {
    fn create(promise: Self) -> Self {
        let address = promise.addr();
        let coroutine = Box::into_raw(Box::new(Coroutine {
            body: None,
            promise,
            address,
            done: false,
            noop: false,
        }));
        COROUTINES_UNSAFE
            .lock()
            .unwrap()
            .insert(address, coroutine.expose_provenance());
        coroutine.cast()
    }

    fn from_promise(promise: Self) -> Self {
        let coroutines = COROUTINES_UNSAFE.lock().unwrap();
        std::ptr::with_exposed_provenance_mut(
            *coroutines
                .get(&promise.addr())
                .expect("ub: not the promise of a coroutine"),
        )
    }

    fn noop() -> Self {
        thread_local! {
            static NOOP: *mut c_void = std::ptr::with_exposed_provenance_mut(*SHARED);
        }
        static SHARED: std::sync::LazyLock<usize> = std::sync::LazyLock::new(|| {
            Box::into_raw(Box::new(noop_coroutine(std::ptr::null_mut::<c_void>())))
                .expose_provenance()
        });
        NOOP.with(|noop| *noop)
    }

    fn with<R>(&self, f: impl FnOnce(&mut Coroutine<Self>) -> R) -> R {
        f(unsafe { &mut *(*self).cast::<Coroutine<Self>>() })
    }

    fn free(&self) {
        let coroutine = unsafe { Box::from_raw((*self).cast::<Coroutine<Self>>()) };
        COROUTINES_UNSAFE.lock().unwrap().remove(&coroutine.address);
    }

    fn next_step() -> &'static LocalKey<Cell<Option<Step<Self>>>> {
        &NEXT_STEP_UNSAFE
    }
}

/// Executes the body up to where it is suspended first.
pub fn start<H: Handle>(handle: &H, body: impl Future<Output = ()> + 'static) {
    handle.with(|coroutine| coroutine.body = Some(Box::pin(body)));
    resume(handle.clone());
}

pub fn resume<H: Handle>(mut handle: H) {
    loop {
        let body = handle.with(|coroutine| {
            assert!(!coroutine.done, "ub: resumes a coroutine that is done");
            coroutine.body.take()
        });
        let Some(mut body) = body else {
            assert!(
                handle.with(|coroutine| coroutine.noop),
                "ub: resumes a coroutine that isn't suspended"
            );
            return;
        };
        let mut context = Context::from_waker(Waker::noop());
        match catch_unwind(AssertUnwindSafe(|| body.as_mut().poll(&mut context))) {
            Ok(Poll::Pending) => {}
            Ok(Poll::Ready(())) => {
                drop(body);
                handle.free();
                return;
            }
            Err(payload) => {
                drop(body);
                handle.free();
                resume_unwind(payload);
            }
        }
        let step = H::next_step()
            .take()
            .expect("a coroutine only awaits suspensions");
        handle.with(|coroutine| {
            coroutine.body = Some(body);
            coroutine.done = !matches!(step, Step::Suspend { last: false, .. });
        });
        match step {
            Step::Unwind(payload) => resume_unwind(payload),
            Step::Suspend { function, call, .. } => {
                match catch_payload(|| unsafe { call(function) }) {
                    Ok(Resumption::Suspend) => return,
                    Ok(Resumption::Resume) => {}
                    Ok(Resumption::Transfer(next)) => {
                        handle = next;
                        continue;
                    }
                    Err(payload) => THROWN.set(Some(payload)),
                }
                handle.with(|coroutine| coroutine.done = false);
            }
        }
    }
}

pub fn destroy<H: Handle>(handle: H) {
    if handle.with(|coroutine| coroutine.noop) {
        return;
    }
    let body = handle.with(|coroutine| coroutine.body.take());
    drop(body.expect("ub: destroys a coroutine that isn't suspended"));
    handle.free();
}

pub fn done<H: Handle>(handle: H) -> bool {
    handle.with(|coroutine| coroutine.done)
}

pub fn promise<H: Handle>(handle: H) -> H {
    handle.with(|coroutine| coroutine.promise.clone())
}

/// Suspends the coroutine that awaits it once.
pub struct Suspension<F> {
    await_suspend: Option<F>,
    last: bool,
    suspended: bool,
}

/// The function calls await_suspend.
pub fn suspend<H: Handle, F: FnOnce() -> Resumption<H>>(
    _: &H,
    await_suspend: F,
) -> impl Future<Output = ()> {
    Suspension {
        await_suspend: Some(await_suspend),
        last: false,
        suspended: false,
    }
}

/// The one of the final suspend point.
pub fn suspend_last<H: Handle, F: FnOnce() -> Resumption<H>>(
    _: &H,
    await_suspend: F,
) -> impl Future<Output = ()> {
    Suspension {
        await_suspend: Some(await_suspend),
        last: true,
        suspended: false,
    }
}

impl<H: Handle, F: FnOnce() -> Resumption<H>> Future for Suspension<F> {
    type Output = ();

    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
        unsafe fn call<H, F: FnOnce() -> Resumption<H>>(function: *mut ()) -> Resumption<H> {
            // It is moved out of the block, which it may drop.
            let function = unsafe { (*function.cast::<Option<F>>()).take() };
            function.expect("it is called once")()
        }
        // SAFETY: the function isn't pinned.
        let this = unsafe { self.get_unchecked_mut() };
        if this.suspended {
            if let Some(payload) = THROWN.take() {
                resume_unwind(payload);
            }
            return Poll::Ready(());
        }
        this.suspended = true;
        H::next_step().set(Some(Step::Suspend {
            function: (&raw mut this.await_suspend).cast(),
            call: call::<H, F>,
            last: this.last,
        }));
        Poll::Pending
    }
}

/// Like exception::catch, for the body of a try block that is an async block.
pub async fn catch<R>(
    handlers: &'static [&'static str],
    body: impl Future<Output = Flow<R>>,
) -> Result<Flow<R>, Caught> {
    let mut body = std::pin::pin!(body);
    std::future::poll_fn(
        |context| match poll_try(handlers, || body.as_mut().poll(context)) {
            Ok(Poll::Pending) => Poll::Pending,
            Ok(Poll::Ready(flow)) => Poll::Ready(Ok(flow)),
            Err(caught) => Poll::Ready(Err(caught)),
        },
    )
    .await
}

/// Calls unhandled_exception. If it throws, so does the function that resumed
/// the coroutine, which is then done.
pub async fn unhandled<H: Handle>(_: &H, caught: Caught, unhandled_exception: impl FnOnce()) {
    let result = catch_unwind(AssertUnwindSafe(unhandled_exception));
    drop(caught);
    if let Err(payload) = result {
        let mut payload = Some(payload);
        std::future::poll_fn(|_| {
            H::next_step().set(payload.take().map(Step::Unwind));
            Poll::<()>::Pending
        })
        .await
    }
}

/// Calls a function when it is dropped.
pub struct OnDrop<F: FnOnce()>(Option<F>);

impl<F: FnOnce()> OnDrop<F> {
    pub fn new(f: F) -> Self {
        OnDrop(Some(f))
    }
}

impl<F: FnOnce()> Drop for OnDrop<F> {
    fn drop(&mut self) {
        if let Some(f) = self.0.take() {
            f()
        }
    }
}
