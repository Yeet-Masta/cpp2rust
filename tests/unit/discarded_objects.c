// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Objects and pointers that are not used.
#include <stdio.h>
static int sum(int (*p)[], int n) {
  int s = 0;
  for (int i = 0; i < n; i++)
    s += (*p)[i];
  return s;
}
struct row {
  int (*cells)[];
};
static void fill(int (*p)[], int n) {
  for (int i = 0; i < n; i++)
    (*p)[i] = i * i;
}
int main(void) {
  int a[4] = {1, 2, 3, 4};
  int (*p)[] = &a;
  printf("%d %d\n", sum(&a, 4), (*p)[2]);
  fill(p, 4);
  struct row r = {&a};
  int *q = *r.cells;
  printf("%d %d %d\n", q[3], (*r.cells)[2], p == (int (*)[]) & a);
  int *e = &(*p)[1];
  printf("%d\n", *e);
  int (*back)[4] = p;
  printf("%zu %d\n", sizeof *back, (*back)[3]);
  return 0;
}
