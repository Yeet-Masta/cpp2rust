# Bit-fields

A value that is stored in a bit-field keeps only the bits of its declared width,
and `sizeof` and code that reads the bytes of a struct depend on where the bits
are, which `GetBitStorages` in `converter_lib` takes from the layout of the
struct in Clang:

```cpp
struct Flags {
  unsigned a : 3;
  int b : 5;
};

flags.a = n;
flags.b++;
```

Unnamed bit-fields are only padding, and aren't fields of the translated struct.

## Unsafe model

Adjacent bit-fields are packed in an array of bytes, and are accessed through
the methods of `BitStorage` in the runtime, which take the first bit and the
number of bits:

```rust
#[repr(C, align(4))]
pub struct Flags {
    __bits0: [u8; 1],
}

match ({ n }, &mut (flags.__bits0)) {
    (__tmp_0, __tmp_1) => {
        (*__tmp_1).set_bits::<u32>(0, 3, __tmp_0);
    }
};
match ({}, &mut (flags.__bits0)) {
    (_, __tmp_2) => {
        (*__tmp_2).set_bits::<i32>(3, 5, (*__tmp_2).bits::<i32>(3, 5).wrapping_add(1));
    }
};
```

The array has the padding that follows the bit-fields, so that the next field is
at the same offset as in C++. A bit-field of a union has an array of its own, as
all of them start at the first bit:

```rust
#[repr(C, align(4))]
pub union U {
    pub all: i32,
    pub low: [u8; 1],
}

u.low.bits::<i32>(0, 3)
```

## Refcount model

A bit-field is translated to a field of its declared type, to which only
truncated values are assigned. `IsTruncatedBitField` tells which fields need
this. The `bits` attribute gives the position in the struct to `ByteRepr`, which
packs the values in the bytes of the struct:

```rust
#[byte_size(4)]
pub struct Flags {
    #[offset(0)]
    #[bits(0, 3)]
    pub a: u32,
    #[offset(0)]
    #[bits(3, 5)]
    pub b: i32,
}
```

As in C++, there are no pointers to bit-fields. They are assigned through a
pointer to the struct.

The accessor of a bit-field of a union returns a `BitsPtr`, which reads and
writes the lowest bits of the bytes of the union:

```rust
impl U {
    pub fn low(this: Ptr<Self>) -> BitsPtr<i32> {
        BitsPtr::new(this.reinterpret_cast(), 3)
    }
}
```
