#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <clang/AST/ASTContext.h>
#include <clang/AST/DeclCXX.h>
#include <llvm/ADT/StringRef.h>

namespace cpp2rust {
// The streams of char have translation rules, which take them to a class of the
// runtime. A program that uses more of them, such as a buffer of its own, wide
// characters or a locale, is parsed again with the headers of cpp2rust/streams,
// which define all of the streams in C++, and is translated without the rules.

// Whether the program is parsed with these headers.
bool UsesStreamLibrary();

// Whether it has to be, and isn't.
bool NeedsStreamLibrary();

// The next translation unit is parsed with them.
void SelectStreamLibrary();

void RequireStreamLibrary();

// Whether a class is one of the streams of the standard, or a base of them.
bool IsStreamClass(const clang::CXXRecordDecl *record);

// Whether a directory of rules/ is for the streams.
bool HasStreamRules(llvm::StringRef dir);

// Looks for the uses that only the headers support.
void CollectStreamUses(clang::ASTContext &ctx);
} // namespace cpp2rust
