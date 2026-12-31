# void Pointers

`void *` is translated as `AnyPtr`, a type-erased `Ptr`. `to_any` erases the
element type and `reinterpret_cast` recovers it:

```c
char data[] = "hi";
void *vp = data;
char *cp = vp;
```

```rust
let data: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::from(*b"hi\0")));
let vp: Value<AnyPtr> =
    Rc::new(RefCell::new((data.as_pointer() as Ptr<u8>).to_any()));
let cp: Value<Ptr<u8>> =
    Rc::new(RefCell::new((*vp.borrow()).reinterpret_cast::<u8>()));
```

`reinterpret_cast` returns the original pointer when the requested type matches
the erased one, and a [byte-level view](./reinterpret.md) otherwise, because C
code commonly casts `A *` to `void *` and reads it back as `B *`.

The `malloc` family allocates and frees through `AnyPtr`, so the returned
pointer is cast to the requested type and cast back to free it:

```c
int *p = malloc(sizeof(int));
*p = 42;
free(p);
```

```rust
// c_malloc(n) is
// Ptr::alloc_array(vec![0u8; n].into_boxed_slice()).to_any()
let p: Value<Ptr<i32>> = Rc::new(RefCell::new(
    c_malloc(::std::mem::size_of::<i32>()).reinterpret_cast::<i32>(),
));
(*p.borrow()).write(42);
c_free((*p.borrow()).to_any());
```

`AnyPtr` also carries `memcpy`, `memset`, and `memcmp`, forwarding to the
`Ptr<u8>` versions from [C Strings](./cstr.md) over the byte view of its
pointee.

Two `AnyPtr` values are equal if they point to the same byte, whatever types
they were erased from.

In GNU C the size of `void` is 1, so arithmetic on a `void *` moves by bytes.
`AnyPtr` has the same operators and `offset` as `Ptr<T>` for this, which return
pointers erased from a `Ptr<u8>`.

Casts between `AnyPtr` and integers use the same `to_int` and `from_int` as
[`Ptr<T>`](./rc.md#integer-casts).
