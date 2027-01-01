// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/Decl.h>
#include <clang/AST/Type.h>

#include <functional>
#include <string>

namespace cpp2rust {

// Whether the variable is an array with so many constant elements, all numbers
// or structs of numbers, that code to initialize it would be slow to compile
// and need much space on the stack. It is constant data instead.
bool IsConstantTable(const clang::VarDecl *decl);

// The value of the array as a constant expression of the unsafe model, for
// which get_name returns the names of structs and fields.
std::string GetConstantTable(
    const clang::VarDecl *decl,
    const std::function<std::string(const clang::NamedDecl *)> &get_name);

// The numbers in the array, and the type of each: that of the elements, or u8
// for the bytes of structs with members of several types.
struct TableData {
  std::string element;
  size_t size;
  std::string values;
};
TableData GetTableData(const clang::VarDecl *decl);

} // namespace cpp2rust
