# Allocation Functions

`new` and `delete` become the allocation of a `Box` or of a `Value`, as
described on the [Pointers and References](./types/pointers.md) page, unless the
program defines the function that allocates the memory:

- an `operator new` or `operator delete` that is a member of the class, or of a
  base of it,
- an `operator new` with placement arguments, e.g., `new (arena) Node`, or
- a replacement of one of the library, e.g., `void *operator new(size_t)`.

`UsesOwnAllocation` finds these expressions, and `ConvertOwnNew` and
`ConvertOwnDelete` translate them to the steps that C++ has: the function is
called with the size, the object is constructed in the memory that it returns,
and the memory is released if the constructor throws.

```cpp
Node *n = new (arena) Node(1);
```

```rust
let mut n: *mut Node = {
    let __m = operator_new_2(16_usize, LvalueRef::bind(arena));
    let __p = (__m as *mut Node);
    Node::constructor_1(__p, 1);
    __p
};
```

The steps are the same in the refcount model, where the memory is an `AnyPtr`,
and the object is made in it as in memory from `malloc`, so it can't be used
after the memory is freed.

The elements of an array with a destructor have their number before them, as
`delete[]` needs it. It has the place that the Itanium ABI gives it
(`GetArrayCookieSize`), since the allocation function is passed a size that
includes it.

## Replaced functions

A program may define the functions of the library in any of its files, so
`CollectAllocationFunctions` looks for them in all of them before one is
translated. The ones that the program doesn't define call others by default,
e.g., `operator new[]` calls `operator new`. `ResolveAllocationFunction` finds
the one that is called in the end, which is called directly.

If the program replaces any, it deletes objects through the vtables of their
classes, as the one that deletes an object is that of its dynamic type.

Only the code of the program calls these functions. Library types, such as
`std::vector`, are those of Rust, and allocate memory with the allocator of
Rust, so a program that counts the allocations doesn't see theirs.

## Failures

An allocation that fails aborts a Rust program. In a program that catches
exceptions, `operator new` is `throwing_operator_New` of
`rules/exception/library.h`, which calls the handler of `std::set_new_handler`
and throws `std::bad_alloc`, and the length of an array passes through
`checked_array_size<T>()`, which throws if the size isn't one that can be
allocated. The `throwing_…` members of `std::vector`, `std::basic_string` and
`std::allocator` check the size in the same way. They, and `malloc()` and
`new (std::nothrow)`, which return a null pointer, only fail for sizes that no
machine has: one that the system refuses for lack of memory still aborts the
containers of Rust.
