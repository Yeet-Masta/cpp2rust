#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <clang/Frontend/CompilerInstance.h>
#include <clang/Frontend/FrontendActions.h>

#include <string>
#include <vector>

namespace cpp2rust {
// The headers of cpp2rust/library and the rules for C++ need C++11. A program
// in C++98 that includes headers of the C++ library is parsed as C++11, without
// the errors for what was valid before.

// Whether the command line selects C++98 or C++03.
bool IsOldStandard(const std::vector<std::string> &args);

// The flags to add to such a command line.
std::vector<std::string>
GetNewStandardFlags(const std::vector<std::string> &args);

// Whether these flags are in use.
bool ReplacesOldStandard();
void SelectNewStandard();

// Finds whether a program includes headers of the C++ library.
class FindLibraryHeaders : public clang::PreprocessOnlyAction {
public:
  explicit FindLibraryHeaders(bool &found) : found_(found) {}

  bool BeginSourceFileAction(clang::CompilerInstance &CI) override;

private:
  bool &found_;
};

// Before C++11 all destructors could throw exceptions.
void AllowThrowingDestructors(clang::Sema &sema);
} // namespace cpp2rust
