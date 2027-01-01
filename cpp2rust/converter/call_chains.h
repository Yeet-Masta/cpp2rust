// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/ASTContext.h>
#include <clang/AST/Decl.h>
#include <clang/AST/Stmt.h>

namespace cpp2rust {
/// Splits a statement with a long chain of calls, like
///   stream << a << b << c;
/// into a block that names the results of some of the calls:
///   { ostream &__chain0 = stream << a << b; __chain0 << c; }
/// The calls nest in Rust otherwise, and rustfmt takes a time that is
/// exponential in their depth. Returns any other statement as it is. Changes
/// the statement, which must only be split once.
clang::Stmt *SplitCallChain(clang::ASTContext &ctx,
                            clang::FunctionDecl *function, clang::Stmt *stmt);
} // namespace cpp2rust
