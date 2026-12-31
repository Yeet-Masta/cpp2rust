// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/ASTContext.h>
#include <clang/AST/Decl.h>

namespace cpp2rust {
// Finds whether the code of the translation unit starts threads.
void CollectThreads(clang::ASTContext &ctx);

// Whether any code of the translation units so far does. If so, the threads
// share the static objects, and construct those in functions once.
bool UsesThreads();

// Whether the program calls pthread_cancel.
bool UsesCancellation();

// Whether a thread that calls the function of C may be cancelled there.
bool IsCancellationPoint(const clang::FunctionDecl *function);

// Whether each thread of the program has its own variable.
bool IsThreadLocal(const clang::VarDecl *decl);
} // namespace cpp2rust
