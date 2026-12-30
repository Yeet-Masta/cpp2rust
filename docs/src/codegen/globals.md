# Global Variables

A global has to be `Sync` in Rust, since every thread can reach it, and `Rc` and
`RefCell`, which a `Value<T>` is made of, are not: neither the reference count
nor the borrow checks are atomic.

If the program starts no threads, the refcount model maps globals to
thread-local storage, which sidesteps the requirement by giving each thread its
own copy.

If it does, that is, if its code refers to `pthread_create`, directly or through
`std::thread` or `thrd_create`, all the threads have to see the same object, so
the globals are declared with macros of
[`libcc2rs::thread`](../runtime/threads.md) instead:

| Variable                                       | Declared with    |
| ---------------------------------------------- | ---------------- |
| Global, or local `static`                      | `shared_static!` |
| `thread_local`, `_Thread_local`, or `__thread` | `thread_static!` |

Both are used like `thread_local!`, through `with`. A local `static` is
initialized once, and a thread that gets to it while another one initializes it
waits.

In the unsafe model a global is a `static mut`, and one whose initializer isn't
a constant expression is wrapped in a `LazyCell`. In a program with threads it
is a `LazyStatic`, which waits as above, or a `LazyThreadLocal`.

`CollectThreads`, in `cpp2rust/converter/threads.cpp`, decides which of these a
program needs. With `--dir`, the files are translated one after another, and
only the uses in those translated so far are known.
