#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <string>
#include <vector>

static inline std::vector<std::string> getPlatformClangBeginFlags() {
  std::vector<std::string> flags = {
      "-resource-dir=" CLANG_RESOURCE_DIR,
      "-isystem" COMPAT_INCLUDE_DIR,
      // The classes of the standard library that are translated from a
      // definition in C++ instead of having translation rules. These headers
      // are not system ones, so that the classes are translated.
      "-I" LIBRARY_INCLUDE_DIR,
      "-D_FORTIFY_SOURCE=0",
      // Declare isalpha and the like only as functions.
      "-D__NO_CTYPE",
  };
#ifdef MACOS_SDK_PATH
  flags.push_back("-isysroot" MACOS_SDK_PATH);
#endif
  return flags;
}

static inline std::vector<std::string> getPlatformClangEndFlags() {
  return {
      "-Wno-gnu-include-next",
      // The headers of the library use features of later standards.
      "-Wno-c++17-extensions",
      "-Wno-c++20-extensions",
  };
}
