# Variadic Functions

Rust has no `...` parameters and no `va_list`. A variadic C function is
translated as a function whose last parameter is a slice of `VaArg`, an enum
with one variant per kind of value C's default argument promotions can produce:

```rust
pub enum VaArg {
    Int(i32),
    UInt(u32),
    Long(i64),
    ULong(u64),
    Double(f64),
    RawPtr(*mut c_void),
    Ptr(AnyPtr),
}
```

At a call site every extra argument is converted with `.into()`, which performs
the promotions (`char` and `short` to `int`, `float` to `double`) and erases
pointers to `AnyPtr` in the refcount model or `*mut c_void` in the unsafe model.
Inside the function, `va_list` is a pointer to the next argument, `Ptr<VaArg>`
in the refcount model and `*const VaArg` in the unsafe model: `va_start` points
it to the first argument, `va_arg(ap, T)` becomes `ap.arg::<T>()`, `va_copy` is
a plain copy of the pointer, and `va_end` is a no-op:

```c
int sum(int count, ...) {
  va_list ap;
  va_start(ap, count);
  int total = 0;
  for (int i = 0; i < count; i++)
    total += va_arg(ap, int);
  va_end(ap);
  return total;
}

sum(3, 10, 20, 30);
```

```rust
pub fn sum_0(count: i32, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    let total: Value<i32> = Rc::new(RefCell::new(0));
    // ...
    (*total.borrow_mut()) += (*ap.borrow_mut()).arg::<i32>();
    // ...
}

sum_0(3, Box::new([10.into(), 20.into(), 30.into()]));
```

`arg::<T>()` goes through the `VaArgGet` trait, implemented for the integer and
floating types, raw pointers, `Ptr<T>`, `AnyPtr`, and `FnPtr<T>`. Integer
variants convert freely among the integer types, as `va_arg` does with types of
the same rank; asking for a pointer where an integer was passed, or the reverse,
panics, as does reading past the last argument.

Variadic libc functions such as `printf` and `fcntl` are handled by
[variadic rules](../rules/writing-rules.md#variadic-functions), whose bodies
receive the same `Box<[VaArg]>`; `format_c` in the
[format module](./io.md#formatting) consumes one to evaluate a format string.

The functions that take a `va_list`, such as `vprintf`, `vsnprintf` and
`vsscanf`, are implemented in Rust in both models, by `format_va` and the
scanner of the [rules for `<stdio.h>`](../rules/library.md): the C library can't
read a list of `VaArg`.

Rust has no `long double`, which is translated to `f64`, so the unsafe model
can't pass one to a function of the C library. A call of `printf`, `scanf` or
one of their variants with such an argument, or a pointer to one, is one of the
function of the runtime that takes a list, e.g., `libcc2rs::unsafe_va::vprintf`.

A pointer to a variadic function of the C library is one to a function of the
program that starts a list and passes it to the function that takes one, e.g.,
`vprintf` for `printf`. `LibraryRedirector` adds these functions, as it does for
the pointers to the other functions that have rules.
