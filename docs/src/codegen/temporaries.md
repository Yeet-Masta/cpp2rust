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

## Long chains of calls

The calls of a chain, such as `out << a << b << c`, nest in Rust where a call
has no translation rule: the block that evaluates a call is the first argument
of the next one. A statement with five or more such calls becomes a block that
names the results of some of them, `__chain0`, `__chain1`, and so on; see
`SplitCallChain` in `cpp2rust/converter/call_chains.cpp`. The chain stays as it
is if it has temporaries whose destruction the program can observe, such as the
object in `Logger() << a << b`.

## Arguments that a rule reads while it modifies another

The body of a rule may read an argument while it borrows another one mutably. If
the argument may be the object that is modified, a part of it, or, in the
refcount model, in the same `Value`, as in `s += s` or `a.text += a.name`, it is
evaluated, or copied, into a variable first; see `ArgsToEvaluateFirst`.
