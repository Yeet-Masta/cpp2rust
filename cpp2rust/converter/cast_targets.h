// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/DeclCXX.h>

#include <vector>

#include "converter/converter_lib.h"

namespace cpp2rust {
// A class that dynamic_cast converts to, from a base of a complete object.
struct CastTarget {
  // The class of the base, or null for any class that has its virtual table
  // pointer in the same object and doesn't name its source.
  const clang::CXXRecordDecl *source;
  const clang::CXXRecordDecl *target;
  // The path from the complete object to the result.
  BasePath path;
};

// The conversions that the virtual table at vptr_path in a complete object of
// decl has: to the only object of the target that the source is a public base
// of, or else between two public bases of the complete object.
std::vector<CastTarget> GetCastTargets(const clang::CXXRecordDecl *decl,
                                       const BasePath &vptr_path);

// Whether a dynamic_cast from decl must name it, as the base with the virtual
// table pointer is a virtual or inaccessible one, whose conversions differ.
bool NamesCastSource(const clang::CXXRecordDecl *decl);
} // namespace cpp2rust
