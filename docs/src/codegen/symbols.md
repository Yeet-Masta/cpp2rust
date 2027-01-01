# Symbol Attributes

Some attributes of functions and variables are instructions to the linker. A
Rust program has no symbols to resolve, so the translator does what the linker
would do (`cpp2rust/converter/symbols.cpp`). For that, the pass over all the
files that precedes the translation collects the names of the linker that they
define (`CollectSymbols`).

- **Weak definitions** (`__attribute__((weak))`) are left out if another file
  has a definition that isn't weak. The first of several weak ones is used.
- **Weak declarations** may have no definition at all. Their address is then
  null, and so `if (hook) hook(x);` tests a null function pointer. This is only
  the case if no file defines the symbol and there is no rule for it.
- **Aliases** (`alias("target")`) are names of the same function or variable.
  Every use is of the name that the target has in Rust, also those in other
  files, and even if the target is `static`.
- **Weak references** (`weakref("target")`) are used in the same way, and are
  null if there is no target.
- **Indirect functions** (`ifunc("resolver")`) get a body that calls the
  function that the resolver returns. The resolver runs at each call, rather
  than once when the program starts.

## Undefined functions and variables

Headers may declare functions that no file of the program defines. C++ only
needs a definition if the linker keeps code that refers to the function, while
Rust needs one for each name. The translator prints a warning, and defines a
function that panics when it is called, or a variable that is zero
(`cpp2rust/converter/undefined.cpp`).

## Versions of a function

Functions of C++ can have versions for the features of the processor:

```cpp
__attribute__((target("default"))) int sum(const int *p, int n);
__attribute__((target("avx2"))) int sum(const int *p, int n);
```

Each version is a function in Rust, whose name has the features: `sum_0` and
`sum_avx2_1`. Code always calls the default version, which starts with a check
for each of the other versions, the best one first:

```rust
pub unsafe fn sum_0(mut p: *const i32, mut n: i32) -> i32 {
    if ((::std::arch::is_x86_feature_detected!("avx2")) as bool) {
        return sum_avx2_1(p, n);
    }
    // ...
}
```

Versions for a model of processor (`target("arch=haswell")`) are never chosen,
nor are those of methods and of variadic functions. `target_clones` only asks
the compiler for several copies of the same code, and is ignored.
