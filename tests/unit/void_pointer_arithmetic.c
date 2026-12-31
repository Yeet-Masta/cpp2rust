// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
struct item {
  int a;
  double b;
};
static void fill(void *base, size_t n, size_t size, int v) {
  for (void *p = base; p < base + n * size; p += size)
    memset(p, v++, size);
}
static int id(void *p) { return *(int *)(p + 4); }
struct view {
  const void *at;
};
int main(void) {
  int a[4] = {1, 2, 3, 4};
  void *p = a;
  printf("%d\n", id(p));
  p = p + sizeof(int);
  printf("%d\n", *(int *)p);
  p++;
  p += 3;
  printf("%d\n", *(int *)p);
  p -= 4;
  ++p;
  --p;
  p--;
  ++p;
  const void *end = &a[4];
  printf("%td %d\n", end - p, end > p);
  struct item *s = malloc(sizeof *s);
  s->b = 2.5;
  void *f = s;
  printf("%g\n", *(double *)(f + offsetof(struct item, b)));
  struct item *back = (void *)&s->b - offsetof(struct item, b);
  back->a = 7;
  printf("%d\n", s->a);
  unsigned char bytes[6];
  fill(bytes, 3, 2, 5);
  printf("%d %d %d\n", bytes[0], bytes[3], bytes[5]);
  struct view v = {a};
  v.at += 8;
  printf("%d %zu %zu\n", *(const int *)v.at, sizeof(void), sizeof(*p));
  const void *q = v.at - 4;
  printf("%d\n", *(const int *)q);
  free(s);
  return 0;
}
