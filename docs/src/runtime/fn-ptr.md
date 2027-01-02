# Function Pointers

A C function pointer can be null, compared for equality, cast to another
function pointer type and back, and stored in a `void *`. A Rust `fn` value can
be called and compared, but it is never null and its type is fixed, so the
refcount model translates function pointers as `FnPtr<T>`, where `T` is the Rust
`fn` type of the target:

```rust
pub struct FnPtr<T> { /* the function, or a pointer to a cast one or a lambda */ }

impl<T> FnPtr<T> {
    pub fn null() -> Self;
    pub fn new(f: T) -> Self;
    pub fn is_null(&self) -> bool;
    pub fn cast<U>(&self) -> FnPtr<U>;
    pub fn call(&self, args...) -> R;
    pub fn to_any(&self) -> AnyPtr;
}
```

A call through it is `fp.call(args)`. Calling a null pointer panics with `ub:`.

An `FnPtr` has the size of a pointer, like a function pointer of C++ and a
lambda with one captured reference. A program may store either in memory for
which it compared their size with that of C++, as classes like `std::function`
do with a small buffer. It is the address of the function itself, so creating,
copying, and calling a function pointer does not allocate, or it points to a
reference-counted `Shared`, whose address has the highest bit set. That has the
address to compare pointers by and the lambda, or the function of another type
that the pointer was cast from.

Rust has no way to write an impl for every `fn` arity at once, so the traits are
implemented by macros for `fn` types of up to 24 parameters.

```cpp
typedef int (*int_fn)(int);
int double_it(int x) { return x * 2; }

int_fn fn = double_it;
int r = fn(5);
```

```rust
let fn_: Value<FnPtr<fn(i32) -> i32>> =
    Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(double_it_0)));
let r: Value<i32> = Rc::new(RefCell::new((*fn_.borrow()).call(5)));
```

## Casts

C code casts function pointers to a different type and calls through the new
type. When the two types are not compatible this is undefined behavior, but the
argument types involved usually have the same representation, so implementations
accept the call and programs rely on it. Below, `add_offset` takes an `int *`,
but is called through a pointer that takes a `void *`:

```c
typedef int (*generic_int_fn)(void *, int);
int add_offset(int *base, int offset) { return *base + offset; }

generic_int_fn gfn = (generic_int_fn)add_offset;
int result = gfn(&val, 42);
```

In Rust `fn(Ptr<i32>, i32) -> i32` and `fn(AnyPtr, i32) -> i32` are unrelated
types. `cast` therefore keeps the original function too, and a call through the
cast pointer converts the arguments to the types of the original, calls it, and
converts what it returns:

```rust
let gfn: Value<FnPtr<fn(AnyPtr, i32) -> i32>> = Rc::new(RefCell::new(
    FnPtr::<fn(Ptr<i32>, i32) -> i32>::new(add_offset_4).cast::<fn(AnyPtr, i32) -> i32>(),
));
let result: Value<i32> =
    Rc::new(RefCell::new((*gfn.borrow()).call(val.as_pointer().to_any(), 42)));
```

This works if the arguments and the return types of the two function types have
the same representation. Otherwise the call panics with `ub:`.

A cast to a different type allocates: the pointer then also keeps the function
it was created with, type-erased, so that casting back to that type can restore
it. A call through the adapter moves each pointer or record argument through a
heap cell, so a value without a copy constructor can be passed too; direct calls
never allocate. Equality compares the address of the function the pointer was
created with.

Casting a function pointer to `void *` is `to_any`, and `AnyPtr::cast_fn::<T>`
recovers it. The casts between function pointers and integers are `to_int` and
`from_int`.

## Lambdas

A lambda is an `FnPtr` too, in both models (see
[Lambdas](../codegen/types/lambdas.md)). One without captures is built with
`new` from a closure, like a function. One with captures is built by the
`lambda!` macro of each model, which declares a struct holding the captures,
with the body as its method, and passes both to `from_lambda` or
`from_lambda_unsafe`:

```rust
impl<A, R> FnPtr<fn(A) -> R> {
    pub fn from_lambda<L>(lambda: L, call: fn(&L, A) -> R) -> Self;
    pub fn from_lambda_unsafe<L>(lambda: L, call: fn(&mut L, A) -> R) -> Self;
}
```

The unsafe model translates function pointers as `Option<unsafe fn>` and uses
`FnPtr` only for lambdas. For this, `FnPtrArg` is also implemented for raw
pointers and for `Option<unsafe fn>`, and derived by the structs and unions of
the unsafe model.
