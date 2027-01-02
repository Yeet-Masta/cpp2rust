// ADDITIONAL_COMPILE_FLAGS: -std=c++23 -fno-builtin-std-forward_like
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Views whose functions have captures.

#include <cstdio>
#include <ranges>
#include <string>
#include <vector>

int main() {
  std::string s = "x";
  int k = 2;
  for (char ch : std::views::iota(1, 4) | std::views::transform([s, k](int i) {
                   return s + std::to_string(i * k);
                 }) | std::views::join_with(','))
    printf("%c", ch);
  printf("\n");
  for (char ch : std::views::iota(1, 4) | std::views::transform([&](int i) {
                   return s + std::to_string(i * k);
                 }) | std::views::join_with(std::string("--")))
    printf("%c", ch);
  printf("\n");
  std::vector<std::vector<int>> v{{1, 2}, {3}, {}};
  for (int x : v | std::views::join_with(0))
    printf("%d ", x);
  printf("\n");
  for (auto &&p : std::views::single(std::pair(s, 3)))
    printf("%s%d\n", p.first.c_str(), p.second);
  auto f = [](int i) { return i + 1; };
  auto t = std::views::single(7) | std::views::transform(f);
  printf("%d\n", *t.begin());
}
