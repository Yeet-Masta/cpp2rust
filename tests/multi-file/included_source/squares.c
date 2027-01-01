// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "common.h"

static int square(int x) { return x * x; }
#define DEFINE_ADD(T)                                                          \
  static T add_##T(T a, T b) { return a + b; }
DEFINE_ADD(int)

#ifndef ONLY_HELPERS
API int sum_of_squares(int n) {
  int sum = 0;
  for (int i = 1; i <= n; ++i)
    sum = add_int(sum, square(i));
  return sum;
}
#endif
