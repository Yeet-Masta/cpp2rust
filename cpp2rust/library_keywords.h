#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <clang/Basic/IdentifierTable.h>
#include <clang/Basic/TokenKinds.h>
#include <clang/Frontend/CompilerInstance.h>
#include <clang/Lex/Preprocessor.h>

namespace cpp2rust {
// The library has constraints in every standard, for which it uses a keyword
// that no program has.
inline void AddLibraryKeywords(clang::CompilerInstance &CI) {
  CI.getPreprocessor().getIdentifierTable().get("__cpp2rust_requires",
                                                clang::tok::kw_requires);
}
} // namespace cpp2rust
