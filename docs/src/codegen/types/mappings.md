# Type Mappings

The table gives the spelling of each C++ type in both models, before any
refcount boxing. `T` stands for the translated inner type.

| C++                                 | Unsafe model                                                 | Refcount model                                      |
| ----------------------------------- | ------------------------------------------------------------ | --------------------------------------------------- |
| `bool`                              | `bool`                                                       | `bool`                                              |
| `int`, `unsigned long`, ...         | `i32`, `u64`, ... (host width)                               | same                                                |
| `float`, `double`                   | `f32`, `f64`                                                 | same                                                |
| `_BitInt(N)`, `unsigned _BitInt(N)` | `i8` to `i128`, `u8` to `u128`                               | same                                                |
| `float _Complex`, `double _Complex` | `Complex<f32>`, `Complex<f64>`                               | same                                                |
| `char`                              | `libc::c_char`                                               | `i8`                                                |
| `size_t` and other typedefs         | by type rule (`usize`), else desugared                       | same                                                |
| `T[N]`                              | `[T; N]`                                                     | `Box<[T]>`                                          |
| `T[n]`, `n` not constant            | `Box<[T]>`                                                   | `Box<[T]>`                                          |
| `T[]`                               | `[T]`                                                        | `Box<[T]>`                                          |
| `struct S`, `enum E`                | `S`, `E`                                                     | same                                                |
| `T *`, `T &`                        | `*mut T`, `*const T`                                         | [`Ptr<T>`](../../runtime/rc.md#values-and-pointers) |
| `Abstract *`                        | `*mut dyn Abstract`                                          | [`PtrDyn<dyn Abstract>`](../../runtime/ptr-dyn.md)  |
| `void *`                            | `*mut ::libc::c_void`                                        | [`AnyPtr`](../../runtime/void.md)                   |
| `R (*)(A)`                          | `Option<unsafe fn(A) -> R>`                                  | [`FnPtr<fn(A) -> R>`](../../runtime/fn-ptr.md)      |
| `va_list`                           | [`Ptr<VaArg>`](../../runtime/va-args.md)                     | [`*const VaArg`](../../runtime/va-args.md)          |
| lambda closure                      | `impl Fn(A) -> R` as a parameter, `_` elsewhere              | same                                                |
| `std::unique_ptr<T>`, ...           | a struct per type ([library in C++](../../rules/library.md)) | same                                                |
| `std::pair<T, U>`                   | `(T, U)`                                                     | `(Value<T>, Value<U>)`                              |
| `std::vector<T>` and other STL      | by type rule (`Vec<T>`)                                      | by type rule (`Vec<T>`)                             |

Other built-ins (`wchar_t`, `long double`, `char16_t`) are omitted. Rvalue
references (`T &&`) have no mapping of their own; they reach the converter only
through `std::move` and implicit move constructors, which are handled by rules
and by the constructor translation.

## User-defined types as rules

When a record or enum declaration is converted,
`Mapper::AddRuleForUserDefinedType` registers it in the mapper's type table: the
C++ name maps to the Rust name, and its pointer form maps to `*mut Name` or
`Ptr<Name>` (`*mut dyn Name` or `PtrDyn<dyn Name>` for abstract classes); nested
records are registered too. This is what makes library types instantiated with
user types translatable: `Mapper::Map` matches `std::vector<Item>` against the
rule for `std::vector<T1>` and then has to map `T1 = Item` through the same
table, which would fail if `Item` were not in it.

## Scalars

`char` is `libc::c_char` in the unsafe model, whose signedness follows the
platform like C's, and `i8` in the refcount model (see
[C Strings](../../runtime/cstr.md)). Since most C implementations have signed
`char`, the refcount model has the same.

### Bit-precise integers

A `_BitInt(N)` has the smallest integer type of Rust with N bits, so N is at
most 128. If that type has more bits, the value is kept in range as that of a
bit-field is: the results of casts and of the assignments that may overflow are
truncated, to `(x << (S - N)) >> (S - N)` if it is signed or `x & mask`
otherwise. So are the results of unsigned arithmetic, which wraps.

### Complex numbers

`libcc2rs::Complex<T>` has the layout of the C type, so the unsafe model passes
it to C functions. Its operators take real operands too, whose missing part
isn't a zero in Annex G of the standard, and the product and the quotient of
complex numbers call the functions that Clang calls (`__muldc3`, ...), which
recover infinities. The conversions are `CastFrom::cast_from`.

`NameComplexParts` (`converter/complex_numbers.cpp`) replaces `__real__ z` and
`__imag__ z` in the AST by the fields `z.re` and `z.im`, which therefore can be
assigned and pointed to like other fields. The functions of `<complex.h>` are in
`rules/complex_h`, and `cpp2rust/library/tgmath.h` chooses them with `_Generic`.

## Arrays

In the refcount model a constant array becomes `Box<[T]>`, dropping the length.
`Ptr<T>` carries only the element type, not `N`, so a `[T; N]` could not be
pointed to without a `Ptr` per length; `Box<[T]>` gives arrays of every length,
and heap arrays, the same shape. `[T; N]` survives only inside `sizeof`, which
becomes `::std::mem::size_of::<[T; N]>()`.

Array parameters decay to pointers as in C.

### Arrays of variable length

A Rust array of arrays needs inner arrays of constant length, so
`FlattenVariableArrays` (`converter/variable_arrays.cpp`) first gives arrays of
variable length a single dimension in the AST. Pointers to them become pointers
to their elements, whose arithmetic multiplies by the lengths:

```c
double a[n][m];         // double a[n * m];
double (*p)[m] = a;     // double *p = a;
p[i][j] = sizeof a[0];  // (p + i * m)[j] = m * sizeof(double);
```

The length of an array doesn't change with the variables that it was computed
from. If one of them may be modified, as it is assigned or its address is taken,
the length is kept in a new variable, declared before the array.

An array of objects with a constructor or a destructor is allocated with `new[]`
instead, and a guard deletes it at the end of the scope.

## Vectors

A type with the attribute `vector_size` or `ext_vector_type` is a
`Vector<[T; N], AlignK>` of `libcc2rs`, which is `Copy` in both models. Its
operators work on each element, a comparison gives a vector of 0 and -1, and its
elements are read and written in place:

```c
typedef int v4 __attribute__((vector_size(16)));
v4 a = {1, 2, 3, 4};
a = a * 2 + (a > 2);
a[1] = 7;
```

`__builtin_shufflevector` and `__builtin_convertvector` are its methods
`shuffle` and `convert_from`. A cast between vectors of the same size keeps the
bytes. The vectors of `bool` are not supported.

The functions `__builtin_elementwise_*` and `__builtin_reduce_*` become closures
on the elements.

### SIMD instructions

The functions of `<immintrin.h>` and of the other headers for x86, up to
AVX-512, are those with the same names in `std::arch`, which `libcc2rs::simd!`
calls. The types `__m128i` and so on are `Vector`s that convert from and to
those of `std::arch`:

```rust
let sum: Vector<[f32; 4], Align16> =
    Vector::from(simd!(_mm_add_ps((a).into(), (b).into())));
```

`cpp2rust/library` has a version of each of these headers. It declares as
functions the macros that take an immediate value, and defines the functions
that take pointers, like `_mm_loadu_si128`, in C, so that the refcount model
translates them, too.

`std::arch` only inlines a function if the program is compiled for its
instructions, with `-C target-feature=+avx2` or `-C target-cpu=native`. The
program works without them if the processor has them. The vectors of MMX
(`__m64`), which Rust doesn't have, and the functions for 16-bit floating-point
numbers of AVX-512 and AVX10, which are unstable in it, aren't supported.

## Typedefs and qualifiers

Typedef names are looked up as type rules before being desugared, which is how
`size_t` maps to `usize` instead of the underlying `unsigned long`.

Constness is dropped: in the unsafe model it survives only as `*const` on
pointers and as a missing `mut` on bindings, and in the refcount model it has no
representation.

The [Pointers and References](./pointers.md) page covers how values of pointer
types are read and written.
