// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Structured bindings of the results of algorithms.
#include <algorithm>
#include <cstdio>
#include <ranges>
namespace ranges = std::ranges;
template <class V, class P>
auto find_next(V &base, P &pattern, ranges::iterator_t<V> it) {
  auto [b, e] =
      ranges::search(ranges::subrange(it, ranges::end(base)), pattern);
  return *b;
}
int main() {
  auto r = std::views::iota(0, 5);
  auto p = std::views::single(3);
  printf("%d\n", find_next(r, p, ranges::begin(r)));
}
