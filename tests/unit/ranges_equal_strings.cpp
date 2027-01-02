// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Comparisons of ranges of strings, and differences of iota views.
#include <algorithm>
#include <cstdio>
#include <limits>
#include <ranges>
#include <string>
#include <string_view>
using namespace std::literals;
int main() {
  printf("%d%d\n", std::ranges::equal("abc"sv, "abc"sv),
         std::ranges::equal("abc"sv, "abd"sv));
  int a[] = {1, 2, 3}, b[] = {1, 2, 3};
  printf("%d\n", std::ranges::equal(a, b));
  printf("%d\n",
         std::ranges::equal("abc"sv | std::views::take(2), std::string("ab")));
  for (auto w : std::views::split("a,b,c"sv, ","sv))
    printf("%d", std::ranges::equal(w, "b"sv));
  puts("");
  auto i = std::views::iota(0ll, 10ll);
  auto d = i.end() - i.begin();
  printf("%d %d\n", d > 0, (int)d);
  unsigned long long imax = std::numeric_limits<unsigned long long>::max();
  auto j = std::ranges::iota_view(0ull, imax);
  auto size = std::ranges::end(j) - std::ranges::begin(j);
  printf("%d %d\n", size > 0, size == imax);
  auto half = size / 2 + 1;
  printf("%d %llu\n", half < size, static_cast<unsigned long long>(half));
}
