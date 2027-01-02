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

A pointer to a function that has a rule, or to a member function of the library,
such as `&std::string::size`, points to a function that calls it, which
`MakeWrapper` adds to the program.

Two more suffixes select a function by its arguments. One whose name ends in
`_generic` is preferred if an argument is a generic lambda, and one that ends in
`_values` if an argument is an iterator of a class whose `operator*` returns an
object rather than a reference, or a reference to an object with a conversion
function to the elements of the container, such as `vector_construct_values`.
Pointers to const objects select these too if the elements have a constructor
that takes the objects by reference to non-const, as the pointers of the
refcount model don't tell these apart.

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

Formatting is defined in this way: `<charconv>` converts the numbers, `<format>`
writes into a `std::string` that it then copies to the output, and `<print>`
writes that string. The compiler has already checked the format strings, so they
are only checked when they are used. A locale is accepted, but has no effect,
and the width of a character outside ASCII is an estimate, as in the standard.

`<chrono>` has the clocks, the calendar and, in `<bits/chrono_io.h>`, the
formats: the parts of a date or a time are collected first, whatever its type,
and then written as the specification says. The names are those of the C locale.
`<bits/cpp2rust_clocks.h>` has the UTC, TAI and GPS clocks and `clock_cast`, and
`<bits/cpp2rust_chrono_parse.h>` reads a date or a time from a stream.
`<bits/cpp2rust_time_zone.h>` has the time zones. The translated program reads
them from the files in `/usr/share/zoneinfo`, as the C library does: the names
from `tzdata.zi`, and the changes of a zone from its compiled file when the zone
is used first. The leap seconds are in the header.

`<regex>` compiles an expression to an automaton, which it runs with a stack of
its own, and `<filesystem>` calls the functions of POSIX, for which there are
[rules](./writing-rules.md). The messages of their exceptions are those of
libstdc++.

`<coroutine>` calls the functions of the runtime, for which there are rules; see
[Coroutines](../codegen/coroutines.md). `<generator>` is written with it.

`<execution>` has the policies, with which an algorithm does the same as without
one, in one thread. `<source_location>` copies the object that the compiler
makes, whose lines are those of the C++ file, like `__LINE__`. The searchers of
`<functional>` and the arrays of `<valarray>` are classes too, and an operator
on a `std::valarray` returns an array, not an expression that is evaluated
later.

`<bits/c++config.h>` turns off `_GLIBCXX_DEBUG` and `_GLIBCXX_PARALLEL`, whose
containers and algorithms are other classes and functions, without rules.

Headers of the system include others inside of `extern "C++" {}`, as `<cmath>`
does, so a visitor that skips the declarations of system headers must not skip a
`LinkageSpecDecl`.

The operators that the program declares in the global namespace are hidden from
rules and library functions, as from the code of the standard library, which
only finds those in the namespaces of their operands.

The containers of `cpp2rust/library` take any allocator, through the functions
of `<bits/cpp2rust_allocator.h>`. For `std::allocator` these are `new` and
`delete`, so the nodes of a container are objects like any other. The memory of
another allocator is raw memory in which the nodes are constructed; see
[Reinterpretation](../runtime/reinterpret.md). An element that uses an allocator
itself is constructed with that of the container if this is a
`std::pmr::polymorphic_allocator` or a `std::scoped_allocator_adaptor`.
`<memory_resource>` has the resources, whose pools are lists of the blocks that
they allocated. Before C++20 a `std::basic_string<char>` may only have the
allocators of `std` and `std::pmr`, as a partial specialization for any other
one takes a constraint.

`<flat_map>`, `<flat_set>` and `<mdspan>` don't come with every version of
libstdc++ that has the rest of C++23, and are written here in full. The entries
of a `std::stacktrace` are always none, which the standard allows.

`<wchar.h>` and `<uchar.h>` define the functions with a `mbstate_t`, which holds
the bytes of a character that isn't complete, and those of wide characters that
have no rule. They are found by C programs too. The characters depend on the
locale of the C library, in both models.

`<argz.h>`, `<envz.h>`, `<fts.h>`, `<mntent.h>`, `<nl_types.h>`, `<obstack.h>`,
`<shadow.h>` and `<netinet/ether.h>` have the functions of glibc in C, as these
take or return structures with pointers or parts of a string. Others only
replace the functions whose structures the runtime doesn't know, such as
`<ucontext.h>`, `<utmp.h>`, `<search.h>`, `<stdio.h>`, `<signal.h>` and
`<pthread.h>`, and call those of the runtime with the members. A header that
programs of all kinds include, like `<signal.h>`, must not include one that
declares more functions, since a program may define its own with the same names.

`<iomanip>` declares the manipulators that have rules, such as `std::setw`, and
defines the others. `std::istreambuf_iterator` calls the members of
`std::streambuf`, which have rules. A stream buffer is the `Stream` that owns it
in Rust, and `rdbuf` makes a stream use the buffer of another.

## Streams: `cpp2rust/streams`

The rules for the streams take them to the class `Stream` of the runtime, which
is short and fast, but has only one kind of buffer, and characters of type
`char`. `cpp2rust/streams` has a second definition of the streams, in C++: the
headers `<ios>`, `<streambuf>`, `<istream>`, `<ostream>`, `<iostream>`,
`<sstream>`, `<fstream>`, `<iomanip>`, `<locale>`, `<codecvt>`, `<syncstream>`
and `<spanstream>`, with all of their classes. The standard streams use the
buffers of the C library.

A program that only needs the rules doesn't use them. `CollectStreamUses`, in
`cpp2rust/converter/stream_library.cpp`, looks for the rest in the code of the
program: a class that inherits from a stream or a stream buffer, streams of
other characters, a `std::locale` or a facet, `std::osyncstream`,
`std::spanstream` or a member of a class such as `std::ios_base::failure`. So
does `LibraryRedirector`, for a function of the streams that no rule matches.
The program is then parsed again with this directory before the others on the
include path, and without the rules of `rules/iostream`, `rules/sstream`,
`rules/fstream` and `rules/iomanip`. `--streams` does this from the start.

With `--dir`, all files have to use the same streams. The pass that collects the
class hierarchy looks for the uses in all of them, and if one without a rule is
found when part of the program is translated already, the translation starts
again.

A `std::locale` has the facets of the C library for its name, which are made
when they are used: `std::numpunct`, `std::ctype` and the others copy what they
need while the locale of the C library is set to it. `std::messages` has no
catalogs. `std::format` uses the `std::numpunct` of a locale. `std::regex` keeps
a locale, but always uses the classifications of the classic one.

## The C++ ABI: `<cxxabi.h>`

`abi::__cxa_demangle` calls `demangle` of the runtime, which is written for it
in `libcc2rs/src/demangle.rs`, and the functions for arrays, like
`__cxa_vec_new`, are written in C++. Those that only the code that a compiler
generates calls, such as `__cxa_throw`, have no translation.

## Headers of libstdc++

`<ranges>`, the parts of `<bits/ranges_*.h>` and some iterator adaptors are
those of libstdc++ itself, as they are written in terms of the concepts and
classes that they define. `TranslatedHeaders`, in
`cpp2rust/translated_headers.cpp`, replaces the contents of these headers in
memory while they are included, with line markers around what is to be
translated, so that it no longer counts as a part of the system. It lists whole
headers, parts of a header between two lines, and the few pieces of text that
have to be written in another way.

The names of the local variables of these headers start with `__`, like those
that the converter generates, and are hence renamed: `__n` to `n_`.

## What is translated

`LibraryUses`, in `cpp2rust/converter/library_uses.cpp`, finds the functions,
classes and variables of both that the program uses, directly or not. Only those
are in the output.
