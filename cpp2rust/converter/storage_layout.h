#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <clang/AST/ASTContext.h>

namespace cpp2rust {
// The struct of a class with virtual bases is larger than the class, as each
// such class has storage for them. Lets the program know the size, e.g., for
// the buffer that it constructs an object in.
void SetStorageLayout(clang::ASTContext &ctx);
} // namespace cpp2rust
