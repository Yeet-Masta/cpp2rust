// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The difference of pointers to objects that may overlap.
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static int overlap(const char *a, const char *b, size_t n) {
  ptrdiff_t d = a - b;
  return d > -(ptrdiff_t)n && d < (ptrdiff_t)n;
}
struct S {
  int k;
  char buf[32];
};
int main(void) {
  char *a = malloc(64), *b = malloc(64);
  char c[64];
  struct S s;
  printf("%d %d %d %d\n", overlap(a, b, 64), overlap(a, a + 8, 64),
         overlap(c, a, 64), overlap(s.buf, c, 32));
  printf("%d\n", (a - b) == (ptrdiff_t)((intptr_t)a - (intptr_t)b));
  printf("%d\n", (a - b) + (b - a) == 0);
  char *end = a + 64;
  printf("%td\n", end - a);
  printf("%d\n", (size_t)(a - (char *)0) == (size_t)(uintptr_t)a);
  free(a);
  free(b);
  return 0;
}
