// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Addresses of the names of structured bindings.
#include <cstdio>
#include <ranges>
#include <string_view>
namespace ranges = std::ranges;
namespace views = std::views;
int main() {
  auto r = views::iota(0, 5) | views::split(1);
  auto s = views::single(r);
  auto j = s | views::join;
  auto f = j.front();
  printf("%d\n", *f.begin());
  for (auto part : views::iota(0, 9) | views::split(4)) {
    for (int i : part)
      printf("%d ", i);
    puts("|");
  }
}
