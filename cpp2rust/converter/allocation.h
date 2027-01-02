// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/ASTContext.h>
#include <clang/AST/Decl.h>
#include <clang/AST/ExprCXX.h>

namespace cpp2rust {

// Finds the allocation functions of the library that the program replaces,
// e.g., operator new(size_t). Has to be called for all translation units before
// one is translated.
void CollectAllocationFunctions(clang::ASTContext &ctx);

// Whether the program replaces any of them, or this one.
bool ReplacesAllocationFunctions();
bool IsReplacedAllocationFunction(const clang::FunctionDecl *function);

// Whether the class, or a base of it, has an operator new or delete.
bool HasMemberAllocation(const clang::CXXRecordDecl *decl, bool is_array);

// Whether objects of the type are allocated or deallocated by a function of the
// program. They then are constructed in the memory that an allocation function
// returns, and not in a Box.
bool HasOwnAllocation(clang::QualType type, bool is_array,
                      bool is_global = false);
bool UsesOwnAllocation(const clang::CXXNewExpr *expr);
bool UsesOwnAllocation(const clang::CXXDeleteExpr *expr);

// The std::align_val_t that the new expression gives to a function of the
// library, or null.
clang::Expr *GetRequestedAlignment(const clang::CXXNewExpr *expr);

// The function that a call of a function of the library calls in the end, as
// the default operator new[], e.g., calls operator new.
clang::FunctionDecl *ResolveAllocationFunction(clang::FunctionDecl *function);

// The function that deallocates an object of the class, if it is deleted
// through a pointer to a base.
clang::FunctionDecl *
GetObjectDeallocationFunction(const clang::CXXRecordDecl *decl);

// The bytes before an array made with new[] that hold its length, or 0 if
// delete[] doesn't need it.
uint64_t GetArrayCookieSize(const clang::ASTContext &ctx, clang::QualType type,
                            const clang::FunctionDecl *operator_new,
                            bool delete_wants_size);

} // namespace cpp2rust
