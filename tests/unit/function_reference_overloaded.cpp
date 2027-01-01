// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// References to overloaded functions that have a translation rule.
#include <cmath>
#include <cstdio>
#include <cstdlib>
int main() {
  int (*f)(int) = ::abs;
  int (*g)(int) = std::abs;
  double (*h)(double) = std::abs;
  printf("%d %d %g\n", f(-3), g(-4), h(-1.5));
}
