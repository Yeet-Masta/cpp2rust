// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/ASTContext.h>

namespace cpp2rust {
// Gives the objects of the compound literals of C, which live as long as the
// block or the program, a variable each. The uses of the values stay as is.
void NameCompoundLiterals(clang::ASTContext &ctx);
} // namespace cpp2rust
