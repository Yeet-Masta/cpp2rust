// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Three-way comparisons of iterators, with <cmath>.
// It includes others in extern "C++" {}.
#include <cmath>
static double Root(double x) { return std::sqrt(x); }

#include <compare>
#include <cstdio>
#include <iterator>
#include <string>
#include <vector>
int main() {
  printf("%g\n", Root(4));
  std::vector<int> v{1, 2, 3};
  auto a = v.begin(), b = v.end();
  printf("%d\n", (a <=> b) < 0);
  printf("%d\n", (v.rbegin() <=> v.rend()) < 0);
  std::vector<int>::const_iterator c = a;
  printf("%d\n", (c <=> b) < 0);
  printf("%d\n", (v.crbegin() <=> v.rend()) < 0);
  std::string s = "ab";
  printf("%d\n", (s.begin() <=> s.end()) < 0);
  printf("%d\n", std::max(v.rbegin(), v.rend()) == v.rend());
  int *p = v.data();
  printf("%d\n",
         (std::reverse_iterator(p + 3) <=> std::reverse_iterator(p)) < 0);
}
