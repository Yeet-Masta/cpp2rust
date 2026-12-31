// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/Decl.h>
#include <clang/Sema/Sema.h>

namespace cpp2rust {
// Gives the arrays of variable length a single dimension, and replaces the
// pointers to them by pointers to their elements, whose arithmetic multiplies
// by the lengths of the dimensions:
//
//   double a[n][m];        double a[n * m];
//   double (*p)[m] = a;    double *p = a;
//   p[i][j] = 1;           (p + i * m)[j] = 1;
//
// The length of a declared array whose variables change is kept in a new
// variable.
//
// An array of objects with constructors or a destructor is allocated with new.
void FlattenVariableArrays(clang::Sema &sema);

// The expression that deletes the array that the variable holds, if any.
clang::Expr *GetArrayDeletion(const clang::VarDecl *var);
} // namespace cpp2rust
