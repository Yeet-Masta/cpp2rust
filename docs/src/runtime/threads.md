# Threads and Atomics

## Threads in the refcount model

`Rc` and `RefCell` aren't thread-safe, so two threads must never use them at the
same time. The refcount model runs each thread of the program in a thread of the
operating system, but only the one that has the _turn_ runs. It is handed over
when the running thread

- waits for something, such as a mutex, a condition variable, or the end of
  another thread,
- calls a function that may block, such as `read`, `poll`, or `waitpid`,
- sleeps or calls `sched_yield`,
- loads an atomic object, so that a loop that waits for a value ends.

The translated program is therefore free of data races, and is as correct as the
original, but not faster than with one thread. A loop that waits for another
thread without doing any of the above, which is undefined behavior in C++, never
ends.

| Function                     | What it does                                         |
| ---------------------------- | ---------------------------------------------------- |
| `spawn_thread(f)`            | Starts a thread and returns its number.              |
| `yield_turn()`               | Lets the other threads run.                          |
| `without_turn(f)`            | Runs `f`, which blocks but uses no shared objects.   |
| `wait_until(deadline, cond)` | Waits until `cond` holds, or for the deadline.       |
| `notify_threads()`           | Makes the waiting threads check their condition.     |
| `exit_thread()`              | Ends the thread, as `pthread_exit` does.             |
| `register_thread_destructor` | Registers the destructor of a `thread_local` object. |

`fork` copies only the thread that calls it, which has the turn in the child.

A thread starts with all signals blocked, and gets the mask of its creator once
it has its first turn, since a handler needs the turn and the number of the
thread.

The synchronization objects of `rules/pthread` are plain values in this model: a
mutex is locked by waiting until it is unlocked and then writing its owner.

## Threads in the unsafe model

The unsafe model calls the functions of `pthread.h` in libc, and the threads run
in parallel.

`pthread_exit` unwinds the stack in both models, so a program that uses it can't
be built with `panic = "abort"`.

## Cancellation

`pthread_cancel` of glibc unwinds the thread from wherever it is, which aborts a
Rust program. Both models have their own cancellation instead, in
`libcc2rs/src/cancel.rs`: it marks the thread and interrupts the function that
it may be blocked in with a signal. The thread then ends as with `pthread_exit`,
which runs the functions of `pthread_cleanup_push`. It checks for the mark

- in the refcount model, whenever it gives up its turn;
- in the unsafe model, in calls of the functions that POSIX calls cancellation
  points, which are wrapped in `cancellable`. This is only done if the program
  uses `pthread_cancel`.

`PTHREAD_CANCEL_ASYNCHRONOUS` is accepted, but the thread still only ends at
these places.

## Attributes and robust mutexes

The attributes of threads, mutexes and the other locks are in
`rules/pthread_attr` and have the values of glibc. A robust mutex whose owner
ends gives `EOWNERDEAD` to the next thread. Those of scheduling and affinity are
passed on to the system.

## User contexts

The contexts of `<ucontext.h>` are those of the C library in the unsafe model.
In the refcount model `makecontext` starts a thread, and `setcontext` and
`swapcontext` give the turn to that of the other context, which has the
identifier of the thread that it runs on. A program that uses them is therefore
one with threads. `setcontext` can't return from a call of `getcontext` a second
time in the refcount model, as the stack of a thread can't go back; the program
ends with a message.

## The C++ and C11 interfaces

`std::thread`, `std::mutex`, `std::condition_variable`, `std::future`, and the
others are [classes written in C++](../rules/library.md#classes-cpp2rustlibrary)
over the functions of `pthread.h`, as are the functions of C11's `threads.h`.

## Atomics

`_Atomic` objects and those of `std::atomic` have the type of their value. The
operations on them are the `atomic_*` functions of `libcc2rs`:

- in the refcount model they are plain reads and writes, since only one thread
  runs;
- in the unsafe model, whose functions end in `_unsafe`, they use the types of
  `std::sync::atomic` for aligned objects of 1, 2, 4, or 8 bytes, and a lock for
  others.

All of them are sequentially consistent, whatever the memory order that the
program asks for. The bytes of padding of an object are cleared before its bytes
are compared.

The classes in `cpp2rust/library` and `cpp2rust/streams` run in both models, so
what threads may share without a lock of the program has to be safe with real
threads: the counts of `std::shared_ptr` and of the facets of a `std::locale`
are changed with the `__atomic_*` builtins, and `std::atomic<std::shared_ptr>`
and the list of facets have a `std::__cpp2rust_lock`, which waits by yielding.

## Volatile Objects and Signals

Each access of a `volatile` scalar has to happen. The unsafe model reads and
writes it with the `volatile_*` functions of `libcc2rs`, which take its address.
The refcount model, whose objects may be in a `RefCell`, passes the values that
are read and written through `std::hint::black_box` instead, so that they are
computed again each time. Bit-fields, the members of packed structs, and objects
that are copied as a whole are accessed like others.

`signal` and `sigaction` install a function of C that calls the handler, as the
functions of the program have the ABI of Rust. The functions of the runtime for
them are in `rules/signal/shim.rs`. `raise` calls the handler itself, so that
the handler can leave it with `siglongjmp` or an exception; neither can leave a
handler that interrupted other code.

In the refcount model, a handler needs the turn, as other code does. One that
interrupts a function that blocks waits for the turn first, and one that
interrupts `wait_until` runs when the thread has the turn again. A signal that
arrives during an access of a `volatile` or atomic object is handled when the
access ends, as the handler may access the same one. For that, such an access is
made while a `libcc2rs::VolatileAccess` exists. The program ends if the handler
accesses another object that the signal interrupted a write of, which is
undefined in C.

The program may also wait for signals with `sigsuspend`, `sigwaitinfo`,
`signalfd`, `ppoll`, and `pselect`. A timer or an operation of `<aio.h>` that
notifies the program with `SIGEV_THREAD` calls the function in a new thread.

`<fenv.h>` calls the functions of C. Like a C compiler without
`#pragma STDC FENV_ACCESS ON`, Rust may compute the operations on objects that
aren't `volatile` at compile time, with the default rounding.
