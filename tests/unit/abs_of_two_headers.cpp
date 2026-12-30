// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cmath>
#include <cstdio>
#include <cstdlib>
int main() {
  int x = -3;
  printf("%d %d %ld %g\n", abs(x), std::abs(x), std::abs(-4L), std::abs(-2.5));
}