// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Headers of the library that <cmath> includes.
// It includes others in extern "C++" {}.
#include <cmath>
static double Root(double x) { return std::sqrt(x); }

#include <algorithm>
#include <cstdio>
#include <iterator>
#include <vector>
struct Num {
  float v;
  explicit Num(float f = 0) : v(f) {}
  bool operator<(const Num &o) const { return v < o.v; }
  bool operator==(const Num &o) const { return v == o.v; }
};
template <class T> struct is_rev : std::false_type {};
template <class T> struct is_rev<std::reverse_iterator<T>> : std::true_type {};
template <class It> void test(It first, It last) {
  std::vector<Num> o(last - first);
  std::copy(first, last, o.rbegin());
  std::partial_sort(first, first + 2, last);
  printf("%d\n", is_rev<It>::value);
}
int main() {
  printf("%g\n", Root(4));
  std::vector<Num> v{Num(3), Num(1), Num(2)};
  test(v.begin(), v.end());
  test(v.rbegin(), v.rend());
  printf("%g %g %g\n", v[0].v, v[1].v, v[2].v);
}
