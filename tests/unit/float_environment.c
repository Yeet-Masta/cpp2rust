// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <fenv.h>
#include <math.h>
#include <stdio.h>
int main(void) {
  feclearexcept(FE_ALL_EXCEPT);
  volatile double z = 0, o = 1, three = 3;
  volatile double r = o / z;
  printf("%d %d\n", fetestexcept(FE_DIVBYZERO) != 0,
         fegetround() == FE_TONEAREST);
  feraiseexcept(FE_INVALID | FE_OVERFLOW);
  printf("%d\n",
         fetestexcept(FE_INVALID | FE_OVERFLOW) == (FE_INVALID | FE_OVERFLOW));
  printf("%d\n", fesetround(FE_UPWARD));
  volatile double up = o / three;
  fesetround(FE_DOWNWARD);
  volatile double down = o / three;
  printf("%d %d %g\n", up > down, isinf(r) != 0, rint(2.5));
  fesetround(FE_TONEAREST);
  printf("%g\n", rint(2.5));
  return 0;
}
