#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <clang/AST/ASTContext.h>

namespace cpp2rust {
// Rewrites the calls through pointers to member functions, (object.*f)(args),
// to calls of functions that take the object as their first argument, which is
// what these pointers are in Rust. If the member is known it is called by name.
void RewriteMemberPointerCalls(clang::ASTContext &ctx);
} // namespace cpp2rust
