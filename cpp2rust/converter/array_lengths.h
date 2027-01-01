// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/Sema/Sema.h>

namespace cpp2rust {
// Makes the new expressions of arrays whose length may be negative throw
// std::bad_array_new_length, if the program includes <new> and catches
// exceptions.
void CheckArrayLengths(clang::Sema &sema);
} // namespace cpp2rust
