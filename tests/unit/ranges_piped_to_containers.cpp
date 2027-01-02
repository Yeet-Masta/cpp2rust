// ADDITIONAL_COMPILE_FLAGS: -std=c++23 -fno-builtin-std-forward_like
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Views that are piped to ranges::to, and reversed views.

#include <cstdio>
#include <iterator>
#include <ranges>
#include <set>
#include <string>
#include <vector>

namespace views = std::views;
int main() {
  auto v = views::iota(0, 5) | std::ranges::to<std::vector>();
  auto wide = v | views::reverse | std::ranges::to<std::vector<long>>();
  printf("%zu %d %ld\n", v.size(), v[4], wide[0]);
  auto sums = views::iota(0, 7) | views::chunk(3) |
              views::transform([](auto part) {
                int sum = 0;
                for (int x : part) {
                  sum += x;
                }
                return sum;
              }) |
              std::ranges::to<std::set>();
  for (int x : sums) {
    printf("%d ", x);
  }
  std::string text = "b,a,b";
  auto words = text | views::split(',') | views::transform([](auto word) {
                 return std::string(word.begin(), word.end());
               }) |
               std::ranges::to<std::vector<std::string>>();
  printf("%zu %s\n", words.size(), words[1].c_str());
  // The reverse iterators of a filtered range have no difference.
  auto odd =
      v | views::filter([](int x) { return x % 2 != 0; }) | views::reverse;
  static_assert(!std::ranges::sized_range<decltype(odd)>);
  static_assert(std::sized_sentinel_for<std::reverse_iterator<int *>,
                                        std::reverse_iterator<const int *>>);
  for (int x : odd | views::take(5)) {
    printf("%d ", x);
  }
  printf("%td\n",
         std::make_move_iterator(v.end()) - std::make_move_iterator(v.begin()));
}
