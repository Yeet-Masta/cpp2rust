# Exceptions

An exception is a Rust panic, whose payload has the object that was thrown. The
runtime is in `libcc2rs/src/exception.rs`, and
`cpp2rust/converter/exceptions.cpp` prepares the AST.

Given

```cpp
int parse(int x) {
  if (x < 0)
    throw std::invalid_argument("negative");
  return x;
}
```

`throw` constructs the object on the heap and lists the types that a handler can
catch it as, by mangled name, with the pointer that each gets. In the refcount
model:

```rust
::libcc2rs::throw(
    {
        let __p = Ptr::alloc(<std_invalid_argument>::zero_init());
        std_invalid_argument::constructor_2(__p.clone(), Ptr::<i8>::from_string_literal(b"negative"));
        __p
    },
    "std::invalid_argument",
    [
        ("St16invalid_argument", |__p| Box::new(__p)),
        ("St11logic_error", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))),
        // and std::exception
    ],
);
```

A `try` block becomes a closure passed to `catch`, with the types that its
handlers accept. The closure returns how it was left, a `Flow`: `Next` at its
end, `Return` with a value for a `return` in it, `Break` or `Continue` of a loop
around it, or `Goto` with the number of a label outside it.

```rust
match ::libcc2rs::catch::<i32>(&["St9exception"], || {
    return ::libcc2rs::Flow::Return(parse_0(-1_i32));
}) {
    Ok(::libcc2rs::Flow::Next) => {}
    Ok(::libcc2rs::Flow::Return(__value)) => return __value,
    Err(__caught) => {
        if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
            let e: Ptr<std_exception> = (__thrown).clone();
            // the handler
        } else {
            unreachable!()
        }
    }
    _ => unreachable!(),
};
```

Panics that aren't exceptions, such as those for undefined behavior, pass
through all handlers. Destructors run during unwinding, as `object!` and
`temporary!` have guards that destroy the object when they are dropped.

If a constructor throws, the parts that are constructed are destroyed: a
constructor has an `UnwindGuard` after each base and member, and the
construction of an array an `ElementsGuard`, which counts its elements. A
destructor that isn't `noexcept` destroys the members with a `ScopeGuard` for
each, as the others have to be destroyed even if it, or the destructor of one of
them, throws. The guards are only there if the program catches exceptions.

An exception that no handler accepts calls `std::terminate`, and so does one
that leaves a `noexcept` function. The functions of the library only throw if
the program has a handler, and panic otherwise; see
[The Library in C++](../rules/library.md).
