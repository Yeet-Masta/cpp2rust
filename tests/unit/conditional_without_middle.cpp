// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <string>
static int calls;
static int next(int n) {
  ++calls;
  return n;
}
static const char *name(bool known) {
  ++calls;
  return known ? "name" : nullptr;
}
int main() {
  int a = 0, b = 3;
  std::printf("%d %d\n", a ?: b, b ?: a);
  std::printf("%d %d %d\n", next(4) ?: 9, next(0) ?: 9, calls);
  std::printf("%s %s %d\n", name(true) ?: "none", name(false) ?: "none", calls);
  (a ?: b) = 7;
  std::printf("%d %d\n", a, b);
  double d = a++ ?: 2.5;
  std::printf("%g %d %g\n", d, a, next(2) ?: 0.5);
  int nested = next(0) ?: next(0) ?: next(6);
  std::printf("%d %d\n", nested, calls);
  int *p = nullptr, *q = p ?: &b;
  *q = 8;
  std::printf("%d\n", b);
}
