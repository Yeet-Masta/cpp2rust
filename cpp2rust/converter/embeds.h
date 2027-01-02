// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/ASTContext.h>

namespace cpp2rust {
// Replaces the bytes that #embed gives to initializer lists by literals.
void ExpandEmbeds(clang::ASTContext &ctx);
} // namespace cpp2rust
