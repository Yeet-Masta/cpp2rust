// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/ASTContext.h>

namespace cpp2rust {
// Converts the arguments of calls to functions of C without a prototype, like
//
//   int f(a, b) char a; float b; { ... }
//
// which are promoted, to the types of the parameters of their definitions.
void ConvertUnprototypedArguments(clang::ASTContext &ctx);
} // namespace cpp2rust
