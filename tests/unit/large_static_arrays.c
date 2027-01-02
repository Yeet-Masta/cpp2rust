// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Static objects that are larger than the stack.

#include <stdio.h>
#include <string.h>
static char heap[24 << 20];
int grid[2048][1024];
static struct {
  int n;
  double d[1 << 20];
} rec;
static int sieve(int n) {
  static _Bool comp[10000001];
  int c = 0;
  for (int i = 2; i <= n; i++) {
    if (comp[i])
      continue;
    c++;
    for (long j = (long)i * i; j <= n; j += i)
      comp[j] = 1;
  }
  return c;
}
int main(void) {
  heap[sizeof heap - 1] = 3;
  grid[2047][1023] = 9;
  rec.d[(1 << 20) - 1] = 1.5;
  rec.n = 2;
  memset(heap, 7, 100);
  printf("%d %d %d %g\n", heap[sizeof heap - 1], heap[99], grid[2047][1023],
         rec.d[(1 << 20) - 1]);
  printf("%d\n", sieve(100000));
  int local[300000];
  memset(local, 0, sizeof local);
  local[299999] = 5;
  printf("%d\n", local[299999]);
  return 0;
}
