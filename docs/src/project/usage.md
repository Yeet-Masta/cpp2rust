# Usage

## Translate a single file

```bash
./build/cpp2rust/cpp2rust --file=<file>.cpp -o=<file>.rs
```

By default, the reference counting model is used (fully safe output). To
generate unsafe Rust instead:

```bash
./build/cpp2rust/cpp2rust --file=<file>.cpp -o=<file>.rs --model=unsafe
```

The streams of C++ are mapped to those of the runtime, unless the program needs
more than these have, such as a stream buffer of its own. `--streams` translates
them from C++ in any case; see
[Streams](../rules/library.md#streams-cpp2ruststreams).

**Minimal example.** Given `hello.cpp`:

```cpp
#include <cstdio>
int main() {
  printf("hello world\n");
  return 0;
}
```

Running `./build/cpp2rust/cpp2rust --file=hello.cpp -o=hello.rs` produces:

```rust
pub fn main() {
    std::process::exit(main_0());
}
fn main_0() -> i32 {
    printf!(b"hello world\n");
    return 0;
}
```

Compile and run with:

```bash
rustc hello.rs -L build/libcc2rs-target/release
./hello
```

## Translate a whole program

First generate a
[`compile_commands.json`](https://clang.llvm.org/docs/JSONCompilationDatabase.html)
for your project. With CMake this is one extra flag:

```bash
cmake -DCMAKE_EXPORT_COMPILE_COMMANDS=ON ..
```

Then run:

```bash
./build/cpp2rust/cpp2rust --dir=<dir> -o <output>.rs
```

`<dir>` must be the directory that contains `compile_commands.json`.

## Leave out unused code

Everything that the files define is translated, including the inline functions
and instances of templates of headers that the program never uses. A C++
compiler drops these, but rustc checks each of them. `--omit-unused` leaves out
what `main` and the initializers of global variables can't reach, which makes
the translation of a program that uses large libraries several times faster to
compile, and take less memory. Code without a `main` function is left as it is.
