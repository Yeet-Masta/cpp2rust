// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Subranges that are made common.
#include <algorithm>
#include <cstdio>
#include <ranges>
#include <string>
namespace ranges = std::ranges;
int main() {
  std::string s = "0123456789";
  ranges::subrange r(s.begin(), s.cend());
  auto c = r | std::views::common;
  auto pos2 = ranges::find(c, '2');
  printf("%c\n", *pos2);
}
