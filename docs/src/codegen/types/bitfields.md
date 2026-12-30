# Bit-fields

A bit-field is translated to a field of its declared type. A value that is
stored in it keeps only the bits of its declared width, as in C++:

```cpp
struct Flags {
  unsigned a : 3;
  int b : 5;
};

flags.a = n;
flags.b++;
```

```rust
match ({ n }, &mut (flags.a)) {
    (__tmp_0, __tmp_1) => {
        (*__tmp_1) = ((__tmp_0) & 0x7);
    }
};
match ({}, &mut (flags.b)) {
    (_, __tmp_2) => {
        (*__tmp_2) = ((((*__tmp_2).wrapping_add(1)) << 27) >> 27);
    }
};
```

A constant that fits the bit-field is assigned as to any other field.
`IsTruncatedBitField` in `converter_lib` tells which fields need this.

> [!WARNING]
>
> The bit-fields of a struct aren't packed, so its layout and size differ from
> those in C++. Code that reads them through another type, such as a union with
> an integer, is not translated correctly.
