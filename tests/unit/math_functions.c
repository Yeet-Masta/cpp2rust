// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <math.h>
#include <stdio.h>
int main(void) {
  double x = 2.5;
  float f = 1.5f;
  int e;
  double ip;
  printf("%g %d\n", frexp(x, &e), e);
  printf("%g %g\n", modf(x, &ip), ip);
  printf("%g %g %g %ld\n", (double)sqrtl(4.0L), erff(f), fma(x, x, 1),
         lrint(x));
  printf("%d %d %d %d\n", isnan(x) != 0, isinf(x) != 0, isfinite(x) != 0,
         signbit(-x) != 0);
  printf("%d %d\n", isnormal(x) != 0, isgreater(x, f));
  printf("%d\n", fpclassify(0.0) == FP_ZERO);
  return 0;
}
