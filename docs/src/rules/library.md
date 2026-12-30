# The Library in C++

Most of the standard library is translated by [rules](./overview.md), which map
a C++ expression to Rust. Some of it is written in C++ instead, and translated
together with the program, like any other code. That takes one definition rather
than one for each model, and it suits what is defined in terms of the rest of
the library: algorithms, members that combine others, and class templates whose
behavior depends on their arguments.

## Functions: `library.h`

A directory of `rules/` may have a `library.h`, with functions for the uses that
its rules don't cover. After the rules of a translation unit are loaded,
`LibraryRedirector` in `cpp2rust/converter/rules/rules_loader.cpp` replaces each
call of the standard library that no rule matches with a call of the function
that has the name for it:

| C++                                    | Name                              |
| -------------------------------------- | --------------------------------- |
| `std::stol(s)`                         | `stol`                            |
| `std::erase(s, c)`, of a `std::string` | `basic_string_std_erase`          |
| `s.erase(i)`                           | `basic_string_erase`              |
| `std::string(s, i)`                    | `basic_string_construct`          |
| `s += c`                               | `basic_string_operator_PlusEqual` |
| the conversion of `s` to another class | `basic_string_convert`            |
| `"a"s`                                 | `literal_s`                       |

The operators are named as in Clang's `OperatorKinds.def`. A member function
takes the object as its first parameter, a reference. A constructor returns the
object, and is called with the template arguments of the class.

```cpp
template <class T1, class T2>
void pair_swap(std::pair<T1, T2> &self, std::pair<T1, T2> &other) {
  std::swap(self.first, other.first);
  std::swap(self.second, other.second);
}
```

Overloads are resolved as in C++. A function only replaces a call if it has the
result type and the parameter types of the function that is called, so an
overload that is missing is reported as a missing rule. A rule always wins: add
one if the use has a natural translation, and a function if it doesn't.

If the program catches exceptions, a function whose name starts with
`throwing_`, e.g., `throwing_stoi`, is preferred to the one without, and to a
rule. It throws the exceptions that C++ does, where the others panic.

A pair is a Rust tuple. If its members are objects of classes that may not be
moved, `pair_construct` of `rules/pair/library.h` replaces the rules of its
constructors: the converter constructs the arguments of `pair_in_place` in the
pair that it returns.

The function templates that no rule is written for, such as most of
`<algorithm>`, are redirected by name before the rules are loaded.

## Classes: `cpp2rust/library`

The headers of `cpp2rust/library` are found before those of the system. Each
defines the classes of the header that it is named after, such as `std::list` or
`std::string_view`, or renames those of the system with macros and includes it
with `#include_next`.

A header has a line marker before its `namespace std`:

```cpp
// Not a system header, even if one includes it.
# 43 "bits/stl_iterator.h"
namespace std {
```

It ends the system header that the file may be included from, whose code isn't
translated. The number is that of the line after it, and has to be updated when
the lines before it change.

The headers have to compile with every version of C++ that has the class, and
names that aren't in the standard are reserved ones, starting with
`__cpp2rust_`.

## What is translated

`LibraryUses`, in `cpp2rust/converter/library_uses.cpp`, finds the functions,
classes and variables of both that the program uses, directly or not. Only those
are in the output.
