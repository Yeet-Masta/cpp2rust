# The Translation Pipeline

<style>pre.mermaid { text-align: center; }</style>

```mermaid
flowchart TD
    driver["<b>cpp2rust</b><br/><code>cpp2rust/cpp2rust.cpp</code>"]
    lib["<b>TranspileSrc / TranspileDir</b><br/><code>cpp2rust/cpp2rust_lib.cpp</code>"]
    action["<b>FrontendAction, ASTConsumer</b><br/><code>cpp2rust/ast_consumer.cpp</code>"]
    factory["<b>CreateConverter</b><br/><code>cpp2rust/converter/factory.cpp</code>"]
    mapper["<b>Mapper::LoadTranslationRules</b><br/><code>cpp2rust/converter/mapper.cpp</code>"]
    conv["<b>Converter / ConverterRefCount</b><br/><code>cpp2rust/converter/</code>"]
    out["<b>output file</b><br/>rustfmt"]
    driver -->|"source or compilation database"| lib
    lib -->|"one per translation unit"| action
    action --> factory
    factory -.->|"first call only"| mapper
    factory --> conv
    conv -->|"rs_code"| out
```

## The stages

1. `cpp2rust` (`cpp2rust/cpp2rust.cpp`) parses the flags, resolves the rules
   directory (see
   [Loading and Matching](../rules/loading.md#finding-the-rules-directory)), and
   calls `TranspileSrc` for `--file` or `TranspileDir` for `--dir`.
2. `TranspileSrc` / `TranspileDir` (`cpp2rust/cpp2rust_lib.cpp`) run clang
   tooling over the source or over every file in `compile_commands.json`, with
   one `FrontendAction` per translation unit.
3. `ASTConsumer::HandleTranslationUnit` calls `CreateConverter`
   (`cpp2rust/converter/factory.cpp`), which loads the translation rules on its
   first call and constructs a `Converter` (`--model=unsafe`) or a
   `ConverterRefCount` (`--model=refcount`).
4. The converter emits the file preamble if this is the first unit, then
   traverses the unit and appends Rust text to `rs_code`.
5. The driver writes `rs_code` to the `-o` path and runs `rustfmt` on it.

## Gotchas

- Every unit is parsed with the platform flags from
  `cpp2rust/compat/platform_flags.h`, which put the
  [compat headers](../rules/compat.md) ahead of the system headers and set
  `-D_FORTIFY_SOURCE=0`, so macro-heavy libc APIs reach the converter as plain
  function calls.
- The headers of `cpp2rust/library` need C++11. A program in C++98 or C++03 that
  includes a header of the C++ library is parsed as C++11, without the errors
  for what was valid before (`cpp2rust/old_standard.cpp`). One that only
  includes C headers keeps its standard.
- `UnrollExpansionStatements` (`cpp2rust/converter/expansion_statements.cpp`)
  replaces each `template for` of C++26 by its instances before the conversion.
- In `--dir` mode `__FILE__` is redefined to the file's basename, so the
  generated code does not embed the absolute paths of the build machine.
- Rules are loaded once per process, and the file preamble is emitted once, by
  the first unit; the bookkeeping that spans units (which declarations and
  records have already been emitted) is kept in `static` members of `Converter`.
- After the last unit, `Converter::EmitOpaqueRecords` appends `pub struct Name;`
  for every record type that was referenced but never defined, so types only
  used behind pointers still compile.
- Then `RemoveRedundantParens` (`cpp2rust/converter/parens.cpp`) removes the
  parentheses around whole expressions. rustc's lint `unused_parens` copies the
  rest of the file for each of them, even if the lint is allowed, which takes
  time that is quadratic in the size of the program. An edge case that the pass
  can't tell apart, like a parenthesized expression after a block, which may be
  a call, stays as it is.
- With `--omit-unused`, `RemoveUnused` (`cpp2rust/converter/unused.cpp`) then
  drops the items that `main` doesn't reach. It works on the Rust code, rather
  than on the AST, as impls of traits and macros use functions that the C++ code
  doesn't. It resolves `Type::name` by the name of the type, and `.name(` to the
  functions of that name of all types that are used.
- A failing `rustfmt` is reported as an error, but the unformatted file stays on
  disk for inspection.
