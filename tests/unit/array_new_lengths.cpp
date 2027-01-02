// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Arrays that new initializes with fewer elements than they have.
#include <cstdio>
#include <cstdlib>
int main() {
  int n = atoi("5");
  int *a = new int[n]{1, 2};
  printf("%d %d %d\n", a[1], a[2], a[4]);
  int (*b)[2] = new int[n][2]{{1, 2}, {3}};
  printf("%d %d %d\n", b[1][0], b[1][1], b[4][1]);
  struct P {
    int x = 7;
    int y;
  };
  P *p = new P[n]{{1, 2}, {3, 4}};
  printf("%d %d %d\n", p[1].y, p[4].x, p[4].y);
  double *d = new double[n]();
  printf("%g\n", d[4]);
  delete[] a;
  delete[] b;
  delete[] p;
  delete[] d;
}
