# Library Types

Library types are translated by [type rules](../../rules/overview.md), or are
[written in C++](../../rules/library.md) and translated with the program like
its own classes. The converter does nothing beyond that for most of them; this
page has examples of both, and the few types that it has code for.

## Smart pointers

`std::unique_ptr`, `std::shared_ptr`, and `std::weak_ptr` are written in C++, in
`cpp2rust/library/bits/unique_ptr.h` and `shared_ptr.h`. Each instantiation that
the program uses becomes a struct, so custom deleters, aliasing pointers and
conversions between pointers work as in C++. Given

```cpp
std::unique_ptr<int> x1 = std::make_unique<int>(0);
std::unique_ptr<int> x2 = std::make_unique<int>(0);
*x2 = 1;
x1 = std::move(x2);
```

the refcount model produces, with `P` for
`std_unique_ptr_int__std_default_delete_int__`:

```rust
object!(x1, (P), |x1| {
    temporary!(__tmp_0: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    ({
        temporary!(__tmp_0 = Rc::new(RefCell::new(0)));
        make_unique_0(x1.clone(), RvalueRef::bind(__tmp_0.as_pointer()))
    })
});
// and x2
({ P::operator_deref(LvalueRef::bind(x2.as_pointer())) })
    .as_pointer()
    .write(1);
assign!(x1 = RvalueRef(x2));
```

An empty class is not empty in Rust, unless it is a base in the unsafe model. A
`unique_ptr` therefore has no field for a deleter without state, and has the
size of a pointer.

## `std::array`

`std::array<T, N>` maps to `[T; N]` in the unsafe model and `Box<[T]>` in the
refcount model (see `rules/array`), like a C array.

## `std::string` and streams

The strings of other characters, such as `std::wstring` and `std::u16string`,
and, since C++20, those with other traits, are partial specializations written
in C++, in `cpp2rust/library/bits/cpp2rust_basic_string.h`; see
[The Library in C++](../../rules/library.md). `std::string` is mapped as
follows.

`std::string` maps to a `Vec` of `char`, i.e., `Vec<libc::c_char>` in the unsafe
model and `Vec<i8>` in the refcount model, that ends with the null character.
The standard streams are a `Stream` of `libcc2rs`, which `rules/iostream` calls
the methods of, unless the program needs more than that has; see
[Streams](../../rules/library.md#streams-cpp2ruststreams).
