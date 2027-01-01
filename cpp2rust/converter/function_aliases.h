// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/ASTContext.h>
#include <clang/AST/Decl.h>

namespace cpp2rust {

// Makes the uses of a function of the C library that only has another name, as
// fopen64 is fopen and sinf32x is sin, uses of the one that the rules have.
void ResolveFunctionAliases(clang::ASTContext &ctx);

// The function for double of one for long double, such as j0 for j0l, if the
// C library declares one. Both types are f64 in Rust.
const clang::FunctionDecl *
GetFunctionForDouble(const clang::FunctionDecl *function);

} // namespace cpp2rust
