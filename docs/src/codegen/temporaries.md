# Temporary Materialization

> TODO: explain how the converter materializes temporaries for expressions that
> need an address but have none (e.g. literals passed where a pointer is
> expected).

## Compound literals

The compound literals of C, such as `&(struct S){1}`, are objects that live as
long as the enclosing block, or the program. `NameCompoundLiterals`, in
`cpp2rust/converter/compound_literals.cpp`, rewrites the AST before the
translation: a literal whose object is used, rather than only its value, becomes
a variable that each evaluation assigns, `*(__literal0 = {1}, &__literal0)`.
