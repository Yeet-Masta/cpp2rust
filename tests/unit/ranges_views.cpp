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

static void test_b_1() {
  std::vector<int> v{5, 3, 1, 4, 2};
  std::set<int> s{3, 1, 2};
  for (int x : s | rv::transform([](int x) { return x * x; }) |
                   rv::filter([](int x) { return x > 1; }))
    printf("%d ", x);
  std::list<int> l{1, 2, 3};
  for (int x : l | rv::reverse)
    printf("%d ", x);
  std::array<int, 3> a{7, 8, 9};
  for (int x : a | rv::drop(1))
    printf("%d ", x);
  int c[] = {4, 5, 6};
  for (int x : c | rv::take(2))
    printf("%d ", x);
  std::string t = "hello";
  for (char ch : t | rv::reverse)
    putchar(ch);
  auto e = v | rv::transform([](int x) { return x + 0.5; });
  std::vector<double> d(e.begin(), e.end());
  printf("%.1f %zu\n", d[0], d.size());
}

static void test_b_2() {
  std::vector<int> v{5, 3, 1, 4, 2};
  std::istringstream in("1 2 3 x");
  for (int x : r::istream_view<int>(in))
    printf("%d ", x);
  std::istringstream in2("a bb");
  for (auto &w : rv::istream<std::string>(in2))
    printf("%s ", w.c_str());
  r::copy(v, std::ostream_iterator<int>(std::cout, ","));
  std::cout << std::endl;
}

static void test_b_3() {
  std::vector<int> v{5, 3, 1, 4, 2};
  int cap = 3;
  auto big = v | rv::filter([cap](int x) { return x > cap; });
  printf("%d %d ", (int)r::distance(big), big.front());
  printf("%d ", big.empty());
  auto even = [](int x) { return x % 2 == 0; };
  auto sq = [](int x) { return x * x; };
  auto pipe = rv::filter(even) | rv::transform(sq);
  for (int x : v | pipe)
    printf("%d ", x);
  auto own = std::vector<int>{1, 2, 3} | rv::transform(sq);
  for (int x : own)
    printf("%d ", x);
  printf("%d %d\n", own[1], (int)own.size());
}

int main() {
  test_b_1();
  test_b_2();
  test_b_3();
  return 0;
}
