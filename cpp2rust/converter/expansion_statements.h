// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/ASTContext.h>

namespace cpp2rust {
// Replaces the expansion statements of C++26, `template for`, by their
// instances.
void UnrollExpansionStatements(clang::ASTContext &ctx);
} // namespace cpp2rust
