// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Constants whose constructors test that they are evaluated at compile time.
#include <cstddef>
#include <cstdio>
#include <initializer_list>
#include <type_traits>
// a constant evaluated constructor of a static object, and std-named classes of
// the program
struct A {
  constexpr A(int n) : n(n), m(__builtin_is_constant_evaluated()) {}
  int n, m;
};
A global = {42};
constexpr unsigned length() {
  return __builtin_is_constant_evaluated() ? 42 : 1;
}
struct View {
  constexpr View(const char *) : len(length()), str() {}
  long len;
  char str;
};
constexpr int pick(int x) {
  if (__builtin_is_constant_evaluated())
    return x;
  return -x;
}
constinit int ci = pick(3);
int dyn(int v) {
  static A local = {5};
  const int k = pick(4);
  int n = pick(6);
  return local.m * 1000 + k * 10 + n + v;
}
int main() {
  constexpr View v("");
  constexpr A arr[] = {1, 2};
  A automatic(3);
  printf("%d %ld %d %d %d %d\n", global.m, v.len, arr[1].m, automatic.m, ci,
         dyn(0));
}
