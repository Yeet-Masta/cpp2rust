# Iterators

A C++ iterator is a pointer-like object: it is dereferenced, compared against
`end()`, and moved with `++` and `--`, and it stays usable across the statements
of a loop body. Rust iterators are consumed by a `for` loop and cannot be
compared or stepped backwards, so the runtime represents C++ iterators with
values of its own.

## Random access iterators

For `std::vector`, `std::string`, and arrays the iterator is a
[`Ptr<T>`](./rc.md) into the container's buffer: `begin()` is `as_pointer()`,
`end()` is `to_end()`, and comparison and arithmetic are the pointer's own.
`Ptr<T>` also implements `Iterator`, yielding a pointer to each element, so a
range-based `for` becomes a Rust `for` over the pointer:

```cpp
std::vector<int> v;
for (auto x : v)
  printf("%d\n", x);
```

```rust
let v: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
for x in v.as_pointer() as Ptr<i32> {
    println!("{}", x.read());
}
```

## Iterators of nodes

`std::map`, `std::list`, and the other containers of nodes, are translated from
C++, with their iterators (see
[The library in C++](../rules/library.md#classes-cpp2rustlibrary)). An iterator
is a pointer to a node, so that it survives insertions and removals elsewhere in
the container. In the refcount model, the use of an iterator to an element that
was removed panics with `ub:`.
