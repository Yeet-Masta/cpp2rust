// ADDITIONAL_COMPILE_FLAGS: -std=c++17
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Paths as strings of UTF-16 and UTF-32.
#include <cstdio>
#include <filesystem>
#include <stdexcept>
#include <string>

static void encodings() {
  std::filesystem::path p = std::filesystem::u8path("a/b");
  printf("%zu %zu\n", p.u16string().size(), p.u32string().size());
  printf("%s\n", p.generic_string().c_str());
}

int main() { encodings(); }
