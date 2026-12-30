// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/ASTContext.h>
#include <clang/AST/Decl.h>
#include <clang/AST/StmtCXX.h>

namespace cpp2rust {
/// Makes the promises of the coroutines objects of the heap, which the
/// variables refer to.
void PrepareCoroutines(clang::ASTContext &ctx);

/// The body of the function if it is a coroutine.
const clang::CoroutineBodyStmt *
GetCoroutineBody(const clang::FunctionDecl *function);

/// Whether evaluating the expression may suspend the coroutine.
bool MaySuspend(const clang::Stmt *stmt);
} // namespace cpp2rust
