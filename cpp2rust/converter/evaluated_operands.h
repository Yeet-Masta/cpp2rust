// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/ASTContext.h>

namespace cpp2rust {
// Moves operands whose value isn't used, but that have side effects, before the
// expression that evaluates them: the object that a static member is named
// through, and the nullptr_t that is converted to a pointer.
void SeparateUnusedOperands(clang::ASTContext &ctx);
} // namespace cpp2rust
