// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/ASTContext.h>
#include <clang/AST/Decl.h>

#include <vector>

#include "converter/converter_lib.h"

namespace cpp2rust {
// Finds the C structs and unions of the system headers that the program uses
// and that have no rule. They are translated like those of the program, which
// have the same layout, so the functions of C can take and return them.
void CollectForeignRecords(clang::ASTContext &ctx, Model model);

// Forgets those of the previous translation unit.
void ForgetForeignRecords();

const std::vector<clang::RecordDecl *> &GetForeignRecords();

// Whether decl is such a record or a member of one.
bool IsForeignRecordOrMember(const clang::Decl *decl);

// Whether the bytes of the record are the same in both languages in the
// refcount model, whose pointers aren't addresses.
bool HasForeignBytes(const clang::RecordDecl *record);
} // namespace cpp2rust
