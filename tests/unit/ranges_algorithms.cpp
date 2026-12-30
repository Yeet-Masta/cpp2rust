// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <array>
#include <cstdio>
#include <iostream>
#include <iterator>
#include <list>
#include <map>
#include <numeric>
#include <ranges>
#include <set>
#include <sstream>
#include <string>
#include <string_view>
#include <vector>

namespace rv = std::views;
namespace r = std::ranges;

static void test_b_4() {
  std::vector<int> v{5, 3, 1, 4, 2};
  std::vector<int> a{1, 2, 3, 4, 6}, b{2, 4, 5}, o;
  r::merge(a, b, std::back_inserter(o));
  for (int x : o)
    printf("%d ", x);
  o.clear();
  r::set_union(a, b, std::back_inserter(o));
  r::set_intersection(a, b, std::back_inserter(o));
  r::set_difference(a, b, std::back_inserter(o));
  for (int x : o)
    printf("%d ", x);
  printf("%d ", r::includes(a, std::vector<int>{2, 3}));
  auto [l, h] = r::equal_range(a, 3);
  printf("%d ", (int)(h - l));
  printf("%d ", (int)(r::upper_bound(a, 3) - a.begin()));
  auto s = r::search(a, std::vector<int>{3, 4});
  printf("%d ", (int)(s.begin() - a.begin()));
  auto m = r::mismatch(a, b);
  printf("%d ", *m.in1);
  r::replace(a, 2, 9);
  r::replace_if(a, [](int x) { return x == 1; }, 8);
  for (int x : a)
    printf("%d ", x);
  r::generate(b, [n = 0]() mutable { return n++; });
  for (int x : b)
    printf("%d ", x);
  printf("%d ", r::lexicographical_compare(b, a));
  printf("%d ", *r::adjacent_find(o));
  r::make_heap(a);
  r::pop_heap(a);
  r::sort_heap(a.begin(), a.end() - 1);
  r::nth_element(a, a.begin() + 2);
  printf("%d ", a[2]);
  do {
  } while (r::next_permutation(b).found);
  for (int x : b)
    printf("%d ", x);
  r::partial_sort(v, v.begin() + 2);
  printf("%d %d %d\n", v[0], v[1], r::clamp(7, 1, 5));
}

static void test_b_5() {
  std::vector<int> v{5, 3, 1, 4, 2};
  struct It {
    int n;
  };
  std::vector<std::string> w{"pear", "fig", "apple"};
  r::sort(w, {}, [](const std::string &s) { return s.size(); });
  for (auto &x : w)
    printf("%s ", x.c_str());
  r::sort(w);
  for (auto &x : w)
    printf("%s ", x.c_str());
  auto f =
      r::find_if(w, [](const std::string &x) { return x.starts_with("f"); });
  printf("%s ", f->c_str());
  r::for_each(w | rv::filter([](auto &x) { return x.size() > 3; }),
              [](std::string &x) { x += "!"; });
  for (auto &x : w)
    printf("%s ", x.c_str());
  auto len = w | rv::transform([](const std::string &s) { return s.size(); });
  printf("%d ", (int)std::accumulate(len.begin(), len.end(), 0));
  auto j = rv::iota('a', 'e');
  for (char c : j)
    putchar(c);
  static_assert(r::range<decltype(j)>);
  printf("%zu %d\n", r::size(v), *r::begin(v));
}

int main() {
  test_b_4();
  test_b_5();
  return 0;
}
