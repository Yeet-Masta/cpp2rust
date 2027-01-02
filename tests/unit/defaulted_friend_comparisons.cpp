// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Defaulted friend operators, which also declare operator ==.

#include <compare>
#include <cstdio>
#include <string>

template <class T> struct Box {
  T v;
  int k = 0;
  friend auto operator<=>(const Box &, const Box &) = default;
};
struct F {
  double d;
  friend std::partial_ordering operator<=>(const F &, const F &) = default;
};
struct E {
  std::string s;
  friend bool operator==(const E &, const E &) = default;
};
struct M {
  int i;
  Box<int> b;
  auto operator<=>(const M &) const = default;
};
struct V {
  int x;
  friend auto operator<=>(V, V) = default;
};
int main() {
  Box<int> a{1}, b{2};
  Box<std::string> s{"x"}, t{"y"};
  printf("%d %d %d %d\n", a == b, a < b, s == t, s != t);
  printf("%d %d\n", F{1} == F{1}, F{1} < F{2});
  printf("%d %d\n", E{"a"} == E{"a"}, E{"a"} != E{"b"});
  printf("%d %d %d\n", M{1, {2}} == M{1, {2}}, M{1, {2}} < M{1, {3}},
         V{1} == V{2});
}
