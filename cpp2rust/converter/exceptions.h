#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <clang/AST/ASTContext.h>
#include <llvm/ADT/ArrayRef.h>

#include <string>

namespace cpp2rust {
// The variable of a handler that points to the object of the exception.
inline constexpr const char kThrownObject[] = "__thrown";

// Rewrites the operands of throw to new expressions that allocate the objects
// of the exceptions, and initializes the variables of the handlers from
// kThrownObject.
void PrepareExceptions(clang::ASTContext &ctx);

// The types of pointers that the handlers of the translation unit catch, each
// of which catches a nullptr too.
llvm::ArrayRef<clang::QualType> GetCaughtPointers();

// Finds whether the code of the translation unit catches exceptions.
void CollectCatches(clang::ASTContext &ctx);

// Whether any code of the translation units so far does.
bool CatchesExceptions();

// Whether any of it calls std::set_unexpected.
bool ReplacesUnexpected();

// The name of a type, without qualifiers, that identifies it in the program.
std::string GetExceptionTypeName(clang::ASTContext &ctx, clang::QualType type);
} // namespace cpp2rust
