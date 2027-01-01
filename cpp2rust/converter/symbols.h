// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/ASTContext.h>
#include <clang/AST/Decl.h>
#include <clang/Sema/Sema.h>

#include <string>

// The attributes that are for the linker: weak, alias, weakref, ifunc, and the
// versions of a function for a target.
namespace cpp2rust {
// The names of a declaration.
struct Symbol {
  // That in the program.
  std::string name;
  // That of the linker, with the location if it has internal linkage.
  std::string key;
};

// Collects the functions and variables that the translation unit defines.
void CollectSymbols(clang::ASTContext &ctx);

// Replaces the references to symbols that the linker would resolve to others,
// or to null pointers as there is no definition of a weak one. Gives bodies to
// the functions of which one is chosen when the program starts.
void ResolveSymbols(clang::Sema &sema);

// The definition that decl is an alias of, if it is one.
const Symbol *FindAliasedSymbol(const clang::NamedDecl *decl);

// Whether the definition is a weak one that another replaces.
bool IsReplacedDefinition(const clang::ValueDecl *decl);

// What to add to the name of a version of a function for a target, e.g.,
// "_avx2". It is empty for the default one.
std::string GetVersionSuffix(const clang::FunctionDecl *decl);
} // namespace cpp2rust
