#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <string>

namespace cpp2rust {

// Removes the items of a program, and the functions and constants of its
// classes, that main and the initializers of global variables don't use. Code
// without a main function is left as it is.
//
// A C++ compiler doesn't emit the inline functions and the instances of
// templates that aren't used either, but rustc has to check them all.
std::string RemoveUnused(std::string code);

} // namespace cpp2rust
