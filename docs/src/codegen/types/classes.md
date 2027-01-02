# Classes and Structs

A class becomes a struct with one field per data member, an `impl` block holding
its constructors and methods, and trait implementations after it. Given

```cpp
class Counter {
  int count_;

public:
  Counter(int start) : count_(start) {}
  ~Counter() { count_ = 0; }
  int get() const { return count_; }
  void set(int v) { count_ = v; }
};
```

the unsafe model produces (without the trait markers, `is_...`)

```rust
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Counter {
    count_: i32,
}
impl Counter {
    pub unsafe fn constructor_1(this: *mut Self, mut start: i32) {
        (&raw mut (*this).count_).write(start);
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Counter);
        return (*this).count_;
    }
    pub unsafe fn set(this: LvalueRef<Self>, mut v: i32) {
        let this = (this.as_ptr() as *mut Counter);
        (*this).count_ = v;
    }
}
impl Destructible for Counter {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Counter);
        (*this).count_ = 0;
    }
}
```

and the refcount model produces

```rust
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Counter {
    #[offset(0)]
    count_: i32,
}
impl Counter {
    pub fn constructor_1(this: Ptr<Self>, mut start: i32) {
        field!(this, count_).write(start);
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, count_).read();
    }
    pub fn set(this: LvalueRef<Self>, mut v: i32) {
        let this = this.as_pointer();
        field!(this, count_).write(v);
    }
}
impl Destructible for Counter {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, count_).write(0);
    }
}
```

Which traits are emitted, and when they are derived rather than written, is on
the [Traits](./traits.md) page.

Fields keep their C++ access: `pub` for public members, nothing for private
ones. A class nested in another class is emitted as its own top-level struct,
named `Outer_Inner` (see [Naming](./naming.md)); Rust has no nested types, and
the outer struct refers to it by that name. A record that is only
forward-declared, or whose definition is never converted because it is only used
behind pointers, is emitted at the end of the file as an empty
`pub struct Name;` (see [The Translation Pipeline](../pipeline.md)).

A constructor is a function that constructs the object in place, at the address
`this`, as in C++: the object never moves, so its address may be stored. Methods
are associated functions that take a reference to the object. A variable of a
class that isn't trivial is declared by `object!`, which runs the constructor on
its storage, and the destructor when it goes out of scope, also if an exception
does so. `temporary!` does the same until the end of the statement.

## Inheritance

The bases of a class are its first fields, `__base`, `__base_1`, and so on, and
a conversion to a base is the pointer to the field (`base_ptr!`, `field_ptr!`).
The conversion back subtracts its offset (`derived_ptr`).

A class with virtual functions has a vtable, a struct of function pointers, and
its objects point to it from the field `__vptr`. Given

```cpp
struct Shape {
  virtual ~Shape() {}
  virtual int area() const { return 0; }
};
struct Square : Shape {
  int side;
  int area() const override { return side * side; }
};
```

both models produce, in outline:

```rust
pub struct Shape {
    pub __vptr: VPtr<Shape_VTable>,
}
pub struct Shape_VTable {
    pub __type: TypeInfo,
    pub __cast: /* the pointer to a type that dynamic_cast asks for */,
    pub __delete: /* destroys and frees the whole object */,
    pub __destroy: /* destroys the whole object, as p->~Shape() */,
    pub area: unsafe fn(LvalueRef<Const<Shape>>) -> i32,
}
pub struct Square {
    pub __base: Shape,
    pub side: i32,
}
```

`Square::area` is the function that the class defines, and
`Square::area_virtual` calls the one in the vtable. Constructors and destructors
set the pointer to the vtable of their own class, so that virtual calls in them
don't reach a derived class.

An abstract class without data members, bases, or non-virtual methods becomes a
trait instead, if its derived classes only implement its methods, and pointers
to it are simple: `*mut dyn Animal` in the unsafe model and
[`PtrDyn<dyn Animal>`](../../runtime/ptr-dyn.md) in the refcount model.
`CollectHierarchies` in `converter_lib` decides this for a whole hierarchy. A
pointer that may be null, that is a part of a class, a template argument, the
operand of `delete`, `dynamic_cast` or `typeid`, or that is cast to a derived
class, requires a vtable. So does a reference to the class, as it isn't a
pointer to a trait object in Rust.

## Aggregates

The initializer list of an aggregate becomes a struct expression, with the
default member initializers of the members that it leaves out. If one of these
uses `this`, there must be an object already, so the members are written one at
a time into the storage of the object, with `this` as the pointer to it:

```cpp
struct Size {
  int width;
  int area = width * width;
};
```

```rust
let (__field, this) = (field_ptr!(__return.clone(), area), __return.clone());
```

## Virtual bases

All the bases of an object with the same virtual base share one object of it. A
Rust struct has the same layout whether it is a base or a complete object, so
each class has, for each of its virtual bases, storage and a pointer:

```cpp
struct A { int a; };
struct B : virtual A { int b; };
struct C : virtual A { int c; };
struct D : B, C {};
```

```rust
pub struct B {
    pub __vbase_ptr: *mut A,
    pub __vbase: VirtualBase<A>,
    pub b: i32,
}
```

A complete `B` uses its own storage. In a `D`, the pointers of `B` and `C` are
to the `A` in the storage of `D`, and the storage of `B` and `C` isn't used. A
conversion to the virtual base reads the pointer (`virtual_base_ptr!`).

A constructor has two functions: `constructor_1` constructs a complete object,
and `constructor_1_base` a base of another, whose virtual bases are constructed
already. `VirtualBase` also has the pointer to the object that has the vtable of
the base, which `area_virtual` finds the overrider with.

The size of a class with virtual bases is hence larger than in C++. The program
sees the larger size, e.g., in the length of a buffer that it constructs an
object in, as Clang gets the layout of such classes from `storage_layout.cpp`.
The bytes of their objects can't be read in the refcount model.

## Templates

Class templates are translated by full instantiation: each instantiation used by
the program becomes its own struct and `impl` block, named after the template
arguments (see [Naming](./naming.md)). `MyContainer<int>` and
`MyContainer<char>` become `MyContainer_int_` and `MyContainer_char_`, each with
a complete copy of the methods specialized for its element type. Nothing is
shared between instantiations, and Rust generics are not used.

## Packed and aligned structs

In the unsafe model `#[repr(C)]` lays most structs out as C++ does. Where the
source asks for another layout, `EmitReprC` and `GetBitStorages` take it from
Clang:

```cpp
#pragma pack(push, 1)
struct Header {
  uint8_t type;
  uint32_t length;
};
#pragma pack(pop)

struct Line {
  char c;
  alignas(16) int v;
};
```

```rust
#[repr(C, packed(1))]
pub struct Header {
    pub type_: u8,
    pub length: u32,
}

#[repr(C, align(16))]
pub struct Line {
    pub c: libc::c_char,
    __pad0: [u8; 15],
    pub v: i32,
}
```

Rust has no references to the fields of a packed struct, so these are updated
through raw pointers, with `read_unaligned` and `write_unaligned`. A field with
an alignment of its own gets explicit padding before it, as Rust aligns types,
not fields. A variable with an alignment of its own is stored as an
`Aligned<T, AlignN>` of the runtime, and a static whose initialiser has elements
of its flexible array member as a `WithFlexibleArray<T, SIZE>`, which has room
for them. The refcount model aligns the addresses of variables as `malloc` does,
to 16 bytes. A class whose pointer to a virtual table is omitted, as no call
needs it, gets neither, since its layout already differs from that in C++.

Rust doesn't accept a struct that is both packed and aligned. The translation of
one is only packed: it has the size and the offsets of the C++ struct, also in
the structs that contain it, but its address may not be aligned.

In the unsafe model an empty base takes no storage, as in C++. Its field is an
`EmptyBase<T>`, which has no size, and a use of the base is one of a `T` at the
address of the field:

```rust
#[repr(C)]
pub struct Counter {
    pub __base: EmptyBase<Mixin_Counter_>,
    pub count: i32,
}
```

The object of an empty class on its own has the field `__empty` for its byte.
Since the byte may also be that of another object, which the empty one is a base
of, no code writes it: the type of the field, `EmptyObject`, has no value, and
an assignment of an empty class only evaluates its operands.

The unsafe model doesn't reuse the storage of members with
`[[no_unique_address]]`, or of the padding at the end of a base that isn't an
aggregate. Rust may write to all the bytes of a struct when it assigns to it,
including its padding, so nothing else can be there. A class with these may be
larger than in C++, which only matters to code that exchanges its bytes with
other programs.

In the refcount model fields have no addresses, and only `#[byte_size]` and the
offsets that the byte representation uses follow the layout.

## Flexible array members

A trailing array member of size 0, 1, or `[]` that C code over-indexes into
memory allocated past the struct is detected with clang's
`isFlexibleArrayMemberLike`. In the unsafe model an access to such a member is
not an array index, which Rust would bounds-check against the declared length,
but pointer arithmetic from the array's start: `s.bytes[i]` becomes
`*s.bytes.as_mut_ptr().add(i as usize)`, and `&s.bytes[i]` the same without the
leading `*`. The refcount model has no dedicated handling; the pattern works
when the array is a union member, because the union accessor returns a `Ptr`
over the whole allocation that can be offset freely.
