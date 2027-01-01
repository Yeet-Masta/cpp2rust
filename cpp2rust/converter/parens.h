// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <string>

namespace cpp2rust {
/// Removes the parentheses around whole expressions from Rust code, such as in
///   let a = (b + c);
/// The lint unused_parens copies the rest of the file for each of them, even if
/// it is not enabled, which takes longer than all else for a large file.
std::string RemoveRedundantParens(std::string code);
} // namespace cpp2rust
