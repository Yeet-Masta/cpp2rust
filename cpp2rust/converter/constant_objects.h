// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/ASTContext.h>

namespace cpp2rust {
// [meta.const.eval]: the initialization of a constant may differ from the one
// that its constructor does at run time. Initializes the variables for which it
// may, and the results of immediate functions, with their values.
void EvaluateConstantObjects(clang::ASTContext &ctx);
} // namespace cpp2rust
