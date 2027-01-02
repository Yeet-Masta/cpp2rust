// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Reversed iota views and their differences.
#include <cstddef>
#include <cstdio>
#include <iterator>
#include <ranges>
int main() {
  auto v = std::views::iota(size_t{0}, size_t{5});
  using R = decltype(v | std::views::reverse);
  using I = std::reverse_iterator<decltype(v.begin())>;
  static_assert(std::weakly_incrementable<I>);
  static_assert(std::input_iterator<I>);
  static_assert(std::sentinel_for<I, I>);
  static_assert(std::ranges::view<R>);
  static_assert(std::ranges::range<R>);
  for (size_t i : v | std::views::reverse | std::views::take(2))
    printf("%zu ", i);
  puts("");
}
