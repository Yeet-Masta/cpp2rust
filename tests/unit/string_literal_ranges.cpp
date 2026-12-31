// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
int main() {
  for (char8_t c : u8"a\u20ac")
    std::printf("%x ", (unsigned)c);
  for (char c : "abc")
    std::printf("%d ", c);
  for (char16_t c : u"ab")
    std::printf("%d ", (int)c);
  const auto &r = u8"xy";
  std::printf("%zu %x\n", sizeof r, (unsigned)r[1]);
  for (wchar_t c : L"q")
    std::printf("%d\n", (int)c);
}
