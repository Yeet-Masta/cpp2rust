// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/Sema/Sema.h>

namespace cpp2rust {
// Whether the exceptions that leave a function are compared with those that its
// specification, such as throw(int), lists.
bool HasCheckedSpecification(const clang::FunctionDecl *function);

// Puts the bodies of those functions in try blocks that call std::unexpected
// for the other exceptions.
void CheckExceptionSpecifications(clang::Sema &sema);
} // namespace cpp2rust
