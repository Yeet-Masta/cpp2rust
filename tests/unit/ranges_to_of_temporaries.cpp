// ADDITIONAL_COMPILE_FLAGS: -std=c++23 -fno-builtin-std-forward_like
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// std::ranges::to of views whose elements are temporary objects.

#include <cstdio>
#include <ranges>
#include <string_view>
#include <vector>
using namespace std::literals;
struct P {
  int a;
};
int main() {
  std::vector<int> a{1, 2};
  auto v = a | std::views::transform([](int x) { return P{x}; }) |
           std::ranges::to<std::vector<P>>();
  printf("%%d\n", v[1].a);
}
