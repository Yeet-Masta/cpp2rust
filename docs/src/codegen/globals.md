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

In the unsafe model a global is a `static mut`, which is wrapped in a
`LazyCell`, as few initializers are constant in Rust. In a program with threads
it is a `LazyStatic`, which waits as above, or a `LazyThreadLocal`.

## Constant tables

The code to construct an array with many constant elements would be slow to
compile and need much space on the stack. If there are at least 4096 numbers in
it, in arrays or structs, `IsConstantTable` returns true, and their values are
data:

```rust
pub static mut table_0: libcc2rs::LazyStatic<[u32; 4096]> =
    libcc2rs::LazyStatic::constant([1, 2, 3, ...]);
```

The elements of the refcount model aren't constant in Rust, so they are made of
the numbers when the array is used first:

```rust
static table_0: Value<Box<[u32]>> = {
    static DATA: [u32; 4096] = [1, 2, 3, ...];
    Rc::new(RefCell::new(libcc2rs::make_table(&DATA, 4)))
};
```

## Static local variables

C++ initializes a static local variable when control passes its declaration for
the first time. If the initializer isn't a constant expression, or the object
has a destructor, `ConvertStaticLocalInit` accesses the variable at the
declaration, which initializes it, even if the function doesn't use it.

That isn't enough for an initializer that uses the variables of the function, or
`this`, as the initializer of a Rust `static` can't. It also isn't for one that
may throw, after which the next call tries again. `HasStaticGuard` finds these
variables. They have a `StaticGuard`, which runs the initializer in the
function, once, and passes the value to the `static`:

```rust
static n_1: Value<i32> = libcc2rs::take_static_value();
static n_1_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();

n_1_guard.init(|| {
    let __static: Value<i32> = Rc::new(RefCell::new((*x.borrow())));
    libcc2rs::put_static_value(__static);
    let _ = n_1.with(|_| ());
});
```

The temporaries that such a reference is bound to are `StaticTemporary` objects,
which live until the program or the thread ends.

## Declarations of headers

A variable with internal linkage of a header is a different object in each file
that includes it. So is a static local variable of a function with internal
linkage. With `--dir`, `GetID` therefore adds the name of the file to the
identity of such variables, and to that of the functions with internal linkage
that use them, directly or through others. The other `static` functions of
headers are translated once.

## Objects that don't move

An object that may hold its own address is constructed where it stays, and not
moved there. These are the objects of the classes for which `MayHoldOwnAddress`
returns true: they have a virtual base, or a constructor and a pointer, or a
base or a member with these. In the unsafe model they are in a `Box`, which the
`LazyCell` holds.

## Self-referential initializers

An initializer may refer to its own variable, directly or through those of
others:

```c
struct list { struct list *next, *prev; };
static struct list head = {&head, &head};
```

Such a variable is zero at first, and a function, `__init_head_0`, stores its
value. `__cpp2rust_init_globals`, which `main` calls first, runs those of the
constant initializers before it initializes the other globals, as C++ does.
`InitRefersToItself` finds these variables. As it looks at the variables that
are converted already, only one of a cycle is initialized this way, even if they
are in several files.

## Finding the threads

`CollectThreads`, in `cpp2rust/converter/threads.cpp`, decides which of these a
program needs. With `--dir`, the files are translated one after another, and
only the uses in those translated so far are known.

## Functions that run before and after main

`__cpp2rust_init_globals` calls the functions with the attribute `constructor`:
first those with a priority, in its order, and then, for each file, the other
ones before its variables are initialized. It registers those with the attribute
`destructor` before anything else, so that they run after the handlers of
`atexit` and the destructors of the global variables.
