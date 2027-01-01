// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Instances of generic lambdas as pointers to functions.

#include <cstdio>
void fun(void (*t)(int)) { t(60); }
int main() {
  fun([](auto p) { printf("%d\n", p); });
  fun([](auto... p) { printf("%d\n", p...); });
  auto l = [](auto a, auto b) { return a + b; };
  int (*fp)(int, int) = l;
  double (*fd)(double, double) = l;
  printf("%d %f %d\n", fp(1, 2), fd(1.5, 2), l(3, 4));
  auto *g = +[](int x) { return x * 2; };
  printf("%d\n", g(4));
}
