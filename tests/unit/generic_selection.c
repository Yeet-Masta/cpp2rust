// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <math.h>
#include <stdio.h>
#define NAME(x)                                                                \
  _Generic((x), int: "int", double: "double", char *: "str", default: "other")
#define SQ(x) _Generic((x), float: sqrtf, default: sqrt)(x)
int main(void) {
  int i = 3;
  double d = 4;
  printf("%s %s %s %s\n", NAME(i), NAME(d), NAME("a"), NAME(1L));
  printf("%g %g\n", SQ(d), SQ(9.0f));
  int a = 1, b = 2;
  _Generic(a, int: a, default: b) = 7;
  __builtin_choose_expr(0, a, b) = 9;
  printf("%d %d\n", a, b);
  printf("%d %d %d\n", isnan(nan("")), isnan(nanf("1")), isnan(nanl("")));
  return 0;
}
