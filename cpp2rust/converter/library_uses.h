#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <clang/AST/ASTContext.h>
#include <clang/AST/DeclBase.h>
#include <llvm/ADT/DenseSet.h>
#include <llvm/ADT/StringRef.h>

namespace cpp2rust {
// The buffer with the definitions of the library.h files of the rules.
inline constexpr llvm::StringLiteral kRuleLibraryBuffer = "<cpp2rust-library>";

// The buffer with the functions of the rules, which the program doesn't call.
inline constexpr llvm::StringLiteral kRulesBuffer = "<cpp2rust-rules>";

// The namespace of the functions that the traits of the rules stand for.
inline constexpr llvm::StringLiteral kRequirementsNamespace =
    "cpp2rust_requirements";

// Whether decl is in the library buffer, or in one of the headers of
// cpp2rust/library, the parts of the standard library that are written in C++
// and translated with the program.
bool IsInLibraryHeader(const clang::Decl *decl);
bool IsInLibraryHeader(const clang::SourceManager &src_mgr,
                       clang::SourceLocation loc);

// The declarations of those headers that a translation unit uses, directly or
// not. Only they are translated.
class LibraryUses {
public:
  explicit LibraryUses(clang::ASTContext &ctx);

  // Whether decl is a function, class or variable of a library header, that is
  // only translated if it is used.
  static bool IsCandidate(const clang::Decl *decl);

  bool IsUnused(const clang::Decl *decl) const;

private:
  llvm::DenseSet<const clang::Decl *> used_;
};
} // namespace cpp2rust
