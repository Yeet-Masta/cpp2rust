# Unions

Given

```c
union Number {
  int i;
  float f;
};

int foo(void) {
  union Number u;
  u.i = 42;
  return u.i;
}
```

the unsafe model produces

```rust
#[repr(C)]
#[derive(Copy, Clone)]
pub union Number {
    pub i: i32,
    pub f: f32,
}
impl Default for Number {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
pub unsafe fn foo_0() -> i32 {
    let mut u: Number = <Number>::default();
    u.i = 42;
    return u.i;
}
```

and the refcount model produces

```rust
pub struct Number {
    __bytes: Box<[u8]>,
}
impl Number {
    pub fn i(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn f(this: Ptr<Self>) -> Ptr<f32> {
        this.reinterpret_cast()
    }
}
impl Default for Number {
    fn default() -> Self {
        Number {
            // 4 is sizeof(union Number): the size of its largest member
            __bytes: Box::from([0u8; 4]),
        }
    }
}
pub fn foo_0() -> i32 {
    let u: Value<Number> = Rc::new(RefCell::new(<Number>::default()));
    (*u.borrow_mut()).i().write(42);
    return (*u.borrow()).i().read();
}
```

(`Clone` and `ByteRepr` impls omitted.)

## Unsafe model

A union is a Rust `union` with `#[repr(C)]` and `#[derive(Copy, Clone)]`, one
field per member with the same types as a struct would have. Rust cannot derive
`Default` for a union, so a hand-written impl zeroes the bytes, which is also
what C's zero-initialization gives. Members are read and written like struct
fields; the whole function is `unsafe`, so no extra block is needed.

A member that is not trivially copyable, e.g., a `std::string`, is a
`ManuallyDrop<T>` field, as Rust doesn't drop the active member of a union
either. It is accessed as a `T`, through a cast of the pointer to the field. A
union with such a member isn't `Copy`, and is only `Clone`, by a copy of its
bytes, if the copy constructor is trivial.

## Refcount model

Rust unions are unusable from safe code, so the refcount model stores the union
as one byte buffer, `__bytes: Box<[u8]>`, sized to the largest member, and emits
one accessor method per member. Each accessor takes a pointer to the union and
[reinterprets](../../runtime/reinterpret.md) it as the member type, returning a
`Ptr<T>` (a `Ptr` to the element type for array members). Member access `u.i`
therefore becomes a call, `u.i()`, and the read or write goes through the
pointer: `.read()` and `.write(v)` for scalars, `.upgrade().deref()` for struct
members whose fields are then accessed as usual.

Because every member views the same bytes, writing through one member and
reading through another has C's semantics: the bytes are reinterpreted, not
converted. This is also why the type must implement `ByteRepr`; the accessor's
`reinterpret_cast` needs the member types to have a byte-level representation.

`Default` fills the buffer with zeros, `Clone` copies the buffer into a fresh
`Value`, and `ByteRepr` copies the buffer in and out. The Rust struct has no
`pub` fields, so translated code can reach the storage only through the
accessors.

A member that holds an object, such as a `std::string`, or that has a destructor
has no representation in bytes (`IsPlainData`). It is stored in a field of its
own, next to `__bytes`, which is marked with `#[object]` and has offset 0 as
every member does. Its accessor returns a pointer to that field. C++ programs
can't tell the difference, as they may only read the member that they
constructed last.

Two objects of a union are at the same address, where the pointers to parts of
them have to be told apart, e.g., the strings that two members start with. A
union with more than one object therefore has a field `__active`, an
`ActiveMember`, which the accessor of an object sets (`Ptr::set_active_member`),
and in which a pointer to an offset is looked up first.

`std::optional`, `std::expected`, and `std::variant` in `cpp2rust/library` keep
their values in such unions, as they do in C++, so that they have the size that
they have in C++ and may be constants.

The bytes of a union are also how it is read from raw memory, such as a file in
memory that is cast to a pointer to a struct: an accessor of a union that is
reached through a reinterpreted pointer reinterprets the bytes of the original
allocation. Objects aren't found there.

## Constructors and methods

The constructors, destructor and methods of a union are translated as those of a
class. A constructor writes a union with the member that it initializes, which
is the one with a default member initializer if the constructor names none, and
a zeroed union if there is no such member. The destructor doesn't destroy any
member.

The members of an anonymous union belong to the class that contains it, whose
constructors initialize them in the same way. `Default` for a union with a
default member initializer gives a union with that member.
