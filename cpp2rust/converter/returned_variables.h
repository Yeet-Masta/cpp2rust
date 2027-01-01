// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/ASTContext.h>
#include <clang/AST/Decl.h>

namespace cpp2rust {
// Finds the local variables that are returned by each return statement in their
// scope, and that C++ compilers construct directly in the storage of the
// result, so that no copy is made. Gives them the type of a reference to it.
void BindReturnedVariables(clang::ASTContext &ctx);

// Whether the variable is the result of its function.
bool IsReturnedVariable(const clang::VarDecl *var);
} // namespace cpp2rust
