// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/ASTContext.h>
#include <clang/AST/Expr.h>

namespace cpp2rust {
// Makes __real__ z and __imag__ z accesses to the fields of a struct, as the
// Rust type of a complex number is one.
void NameComplexParts(clang::ASTContext &ctx);

// Whether the cast is from or to a complex number.
bool IsComplexCast(const clang::CastExpr *expr);
} // namespace cpp2rust
