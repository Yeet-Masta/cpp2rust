# Coroutines

The body of a coroutine becomes an `async` block, from which rustc makes the
state machine that C++ compilers make themselves. The variables of the coroutine
are those of the block, and are destroyed when it is dropped. The runtime is in
`libcc2rs/src/coroutine.rs`, the translation in
`cpp2rust/converter/coroutines.cpp`, and `std::coroutine_handle` in
`cpp2rust/library/coroutine`, whose members call the runtime.

Given

```cpp
Generator count(int n) {
  for (int i = 0; i < n; ++i)
    co_yield i;
}
```

the function allocates the promise and the coroutine, gets the object that it
returns, and starts the block. In the refcount model, without the temporaries:

```rust
pub fn count_0(__return: Ptr<Generator>, mut n: i32) {
    let __promise = Ptr::alloc(<Generator_promise_type>::default());
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    Generator_promise_type::get_return_object(LvalueRef::bind(__promise.clone()), __return.clone());
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            let _owned___promise = ::libcc2rs::coroutine::OnDrop::new(/* deletes the promise */);
            // awaits initial_suspend()
            let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async {
                // the body, and return_void()
                ::libcc2rs::Flow::Next
            })
            .await;
            if let Err(__caught) = __result {
                ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                    // unhandled_exception()
                })
                .await;
            }
            // awaits final_suspend()
        }
    });
}
```

Scalar parameters and references are moved into the block. An object that is a
parameter is moved to the heap first, and deleted after the promise.

## Suspension

`co_await` and `co_yield` evaluate the awaiter, call `await_ready()`, and, if it
returns `false`, await a `suspend` with a closure that calls `await_suspend()`:

```rust
let __awaiter_0: Ptr<Tick> = /* the awaiter */;
if !Tick::await_ready(LvalueRef::bind(__awaiter_0.clone())) {
    let __await_suspend = {
        let __awaiter_0 = __awaiter_0.clone();
        let __frame = __frame.clone();
        move || {
            Tick::await_suspend(LvalueRef::bind(__awaiter_0.clone()), /* the handle */);
            ::libcc2rs::coroutine::Resumption::Suspend
        }
    };
    ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
}
Tick::await_resume(LvalueRef::bind(__awaiter_0.clone()))
```

The closure isn't called by the block, as `await_suspend()` may resume the
coroutine, on another thread as well, or destroy it. The block returns
`Poll::Pending`, and `resume()` calls the closure after it has stored the block.
The closure returns whether the coroutine stays suspended, is resumed, for an
`await_suspend()` that returned `false`, or transfers to another coroutine. The
transfer is a loop in `resume()`, so chains of coroutines of any length don't
use the stack. No waker is involved, and nothing else can be awaited.

## Handles

A handle has the address of the `Coroutine` of the runtime. The address of a
promise leads to its coroutine, for `from_promise()`, through a map. When the
block ends without being suspended at the final suspend point, the coroutine is
freed. In the refcount model, resuming a coroutine that was destroyed, is done
or is running panics.

## Exceptions

A `try` block in a coroutine is an `async` block passed to `coroutine::catch`,
which catches the panics of each poll, so that its handlers are only active
while the coroutine runs. An exception of `await_suspend()` is thrown again in
the coroutine. One of `unhandled_exception()` is thrown by `resume()`, and the
coroutine is then done.

## Lambdas

A coroutine that is a lambda refers to its captures after the call. `lambda!`
recognizes the `async move` block, in which it accesses them through a pointer
to the lambda in the unsafe model, and through references that share them in the
refcount model, where they hence outlive the lambda.

## Limitations

- The frame is allocated by Rust. `operator new` and `operator delete` of the
  promise aren't called, nor is `get_return_object_on_allocation_failure()`, and
  the allocator of a `std::generator` isn't used.
- The address of a handle can't be converted to the promise at a fixed offset,
  as code that depends on the ABI does.
- The promise is constructed with references to scalar parameters that aren't
  those that the body uses, so it can only read them in its constructor.
