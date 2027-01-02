// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The addresses of what iterators and smart pointers refer to.
#include <cstdio>
#include <iterator>
#include <memory>
#include <ranges>
#include <span>
#include <string>
#include <string_view>
#include <vector>
int main() {
  int x[] = {1, 2, 3, 4, 5};
  std::span r(x, x + 5);
  auto v = std::views::counted(r.begin(), 4);
  printf("%zu %d\n", v.size(), v.back());
  std::vector<int> w{5, 6};
  printf("%d\n", std::views::counted(w.begin(), 2).back());
  printf("%d\n", *std::to_address(r.begin()));
  std::string s = "abc";
  printf("%s\n", std::to_address(s.begin()));
  auto p = std::make_unique<int>(4);
  printf("%d\n", *std::to_address(p));
}
