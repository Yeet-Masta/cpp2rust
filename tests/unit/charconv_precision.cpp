// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Numbers that are written with large precisions.
#include <charconv>
#include <climits>
#include <cstdio>
#include <string_view>
int main() {
  char b[64];
  for (auto f : {std::chars_format::fixed, std::chars_format::scientific,
                 std::chars_format::general}) {
    auto r = std::to_chars(b, b + 64, 1.337, f, INT_MAX);
    printf("%d %d\n", r.ec == std::errc::value_too_large, r.ptr == b + 64);
  }
  static char big[3000];
  auto r = std::to_chars(big, big + 3000, 2.5e-7, std::chars_format::scientific,
                         1200);
  printf("%d %.9s %s\n", int(r.ptr - big), big, r.ptr - 4);
  r = std::to_chars(b, b + 5, 123456.0);
  printf("%d\n", r.ec == std::errc::value_too_large);
}
