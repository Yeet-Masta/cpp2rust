// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/Lex/PPCallbacks.h>

namespace cpp2rust {
// Some headers of libstdc++ are written in terms of the rest of the library,
// so they are translated with the program instead of having rules. This makes
// clang take them for headers of the program.
class TranslatedHeaders : public clang::PPCallbacks {
public:
  explicit TranslatedHeaders(clang::SourceManager &src_mgr)
      : src_mgr_(src_mgr) {}

  void InclusionDirective(clang::SourceLocation, const clang::Token &,
                          llvm::StringRef file_name, bool,
                          clang::CharSourceRange,
                          clang::OptionalFileEntryRef file, llvm::StringRef,
                          llvm::StringRef, const clang::Module *, bool,
                          clang::SrcMgr::CharacteristicKind) override;

  // Whether the file, which isn't a system header, is one of them.
  static bool Contains(llvm::StringRef path);

private:
  clang::SourceManager &src_mgr_;
};
} // namespace cpp2rust
