// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Objects with the largest alignment.

#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
union Al {
  max_align_t a;
  char c[32];
};
struct R {
  int n;
  max_align_t m;
};
int main(void) {
  union Al u;
  u.c[0] = 3;
  printf("%d %d\n", u.c[0], (int)(sizeof(union Al) >= 32));
  struct R r = {4};
  printf("%d\n", r.n);
  max_align_t *p = malloc(sizeof *p);
  printf("%d\n", ((size_t)p % 8) == 0);
  free(p);
  void *a = &r, *b = &r.n;
  printf("%d\n", a == b);
  return 0;
}
