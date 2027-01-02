// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/ASTContext.h>

namespace cpp2rust {
// The start of the names of these variables.
inline constexpr const char *kTemplateObjectPrefix = "__template_object";

// [temp.param]/8: a template parameter of class type names an object with
// static storage duration. Gives each object of the program a variable.
void NameTemplateObjects(clang::ASTContext &ctx);

// An expression that evaluates to a constant, or null if there is none.
clang::Expr *MakeConstantExpr(clang::ASTContext &ctx, clang::SourceLocation loc,
                              const clang::APValue &value,
                              clang::QualType type);
} // namespace cpp2rust
