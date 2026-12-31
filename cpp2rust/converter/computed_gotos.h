// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/ASTContext.h>

namespace cpp2rust {
// Replaces the addresses of labels, like &&label, by numbers that are cast to
// pointers, and goto *address by a switch over them with a goto for each label.
void ReplaceComputedGotos(clang::ASTContext &ctx);
} // namespace cpp2rust
