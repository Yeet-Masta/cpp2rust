// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The refcount model borrows an object to access it, so a signal handler that
// accesses the same volatile or atomic object can't run at the same time.
// It is called when the access ends.

use std::cell::Cell;
use std::marker::PhantomData;

const SIGNALS: usize = 65;

type DeferredHandler = Box<dyn FnOnce()>;

thread_local! {
    static ACCESSES: Cell<u32> = const { Cell::new(0) };
    static IS_DEFERRED: Cell<bool> = const { Cell::new(false) };
    // Accessed only while all signals are blocked. A signal is pending once.
    static DEFERRED: [Cell<Option<DeferredHandler>>; SIGNALS] =
        const { [const { Cell::new(None) }; SIGNALS] };
}

pub struct VolatileAccess(PhantomData<*const ()>);

impl VolatileAccess {
    #[allow(clippy::new_without_default)]
    #[inline]
    pub fn new() -> Self {
        ACCESSES.set(ACCESSES.get() + 1);
        VolatileAccess(PhantomData)
    }

    // The value was read during the access, which ends.
    #[inline]
    pub fn get<T>(self, value: T) -> T {
        std::hint::black_box(value)
    }
}

impl Drop for VolatileAccess {
    #[inline]
    fn drop(&mut self) {
        ACCESSES.set(ACCESSES.get() - 1);
        if IS_DEFERRED.get() && !is_accessing() {
            run_deferred();
        }
    }
}

pub fn is_accessing() -> bool {
    ACCESSES.get() != 0
}

// Called in a signal handler, for which all signals are blocked.
pub fn defer_signal(signal: i32, handler: DeferredHandler) {
    DEFERRED.with(|deferred| deferred[signal as usize].set(Some(handler)));
    IS_DEFERRED.set(true);
}

#[cold]
fn run_deferred() {
    IS_DEFERRED.set(false);
    for signal in 0..SIGNALS {
        let handler = crate::without_signals(|| DEFERRED.with(|deferred| deferred[signal].take()));
        if let Some(handler) = handler {
            handler();
        }
    }
}
