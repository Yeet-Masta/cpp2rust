// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/ASTContext.h>
#include <clang/AST/Decl.h>
#include <clang/AST/Stmt.h>
#include <clang/AST/StmtCXX.h>

#include <optional>
#include <vector>

namespace cpp2rust {
// Finds the statements that the jumps of the program, i.e., goto and the case
// labels, enter elsewhere than at their start.
void CollectJumps(clang::ASTContext &ctx);

// Whether the statements in stmt are made blocks of the goto_block around it,
// because a jump enters it.
bool IsFlattened(const clang::Stmt *stmt);

// Whether the compound statement is translated to a goto_block: a label in it,
// maybe in a flattened statement, is the target of a goto.
bool IsGotoBlock(const clang::Stmt *stmt);

// The variables of the block of a goto_block, or of the only statement of one,
// that are declared before it, as several of its blocks may use them.
std::vector<clang::VarDecl *> GetHoistedVars(clang::Stmt *stmt);

// Whether the variable, which is hoisted, exists where the label is, so that a
// jump to it doesn't destroy the variable.
bool IsInScope(const clang::VarDecl *var, const clang::LabelDecl *label);

// Whether a goto has the label as its target.
bool IsJumpTarget(const clang::LabelDecl *label);

// The statements that call setjmp, which longjmp enters again, are labeled.
// Returns the labels in the body of a function, without those in try blocks,
// or in a try block.
std::vector<const clang::LabelDecl *> GetSetjmpLabels(const clang::Stmt *block);

// The position of the label of the statement that has the call to setjmp.
std::optional<size_t> GetSetjmpIndex(const clang::CallExpr *call);

// Whether the label is in the block of the try statement.
bool IsInTryBlock(const clang::LabelDecl *label, const clang::CXXTryStmt *stmt);
} // namespace cpp2rust
