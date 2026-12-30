# Enums

A variable of an enum can hold any value of its underlying type, such as a
combination of flags, whether or not an enumerator has it. A Rust `enum` can't,
so an enum becomes an alias of its underlying type, with a constant for each
enumerator. Given

```cpp
enum Color { RED, GREEN, BLUE };
enum class Mode : unsigned char { Read = 1, Write = 2 };
```

both models produce

```rust
pub type Color = u32;
pub const Color_RED: Color = 0;
pub const Color_GREEN: Color = 1;
pub const Color_BLUE: Color = 2;
pub type Mode = u8;
pub const Mode_Read: Mode = 1;
pub const Mode_Write: Mode = 2;
```

The underlying type is the one that clang picks for the target if the enum
doesn't have a fixed one. A cast between an enum and a number is a cast with
`as`, a zero-initialized enum is 0, and the traits of the runtime, such as
`ByteRepr`, are those of the integer. Since two enums can be the same Rust type,
functions that are overloaded on them are told apart by their names, as all
[overloaded functions](./naming.md) are.

An enumerator is always spelled with the name of its enum, scoped or not. An
enum that is only named by a typedef (`typedef enum { ... } Tag;`), or not at
all, is named as other anonymous types are (see [Naming](./naming.md)).
