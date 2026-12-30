// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdio.h>
struct S {
  int a;
  const char *n;
};
static int *g = (int[]){7, 8, 9};
static struct S *gs = &(struct S){5, "five"};
int main(void) {
  int *p = (int[]){1, 2, 3};
  p[1] = 9;
  printf("%d %d\n", p[0], p[1]);
  struct S *s = &(struct S){.a = 4};
  s->a++;
  printf("%d\n", s->a);
  g[0]++;
  printf("%d %s\n", g[0], gs->n);
  struct S *last = 0;
  for (int i = 0; i < 3; i++) {
    struct S *q = &(struct S){i, "l"};
    q->a += 10;
    if (i == 2)
      last = q, printf("%d\n", last->a);
  }
  int k = (int){3} + *&(int){4};
  printf("%d\n", k);
  int *z = &(int){k};
  *z += 1;
  printf("%d %d\n", *z, k);
  struct S arr[2] = {{1, "a"}, {2, "b"}};
  struct S **pp = (struct S *[]){&arr[0], &arr[1], NULL};
  for (; *pp; pp++)
    printf("%s", (*pp)->n);
  printf("\n");
  extern int cm(void);
  printf("%d\n", cm());
  return 0;
}
struct P {
  int n;
  int *v;
};
static int count;
static int next(void) { return ++count; }
int cm(void) {
  int x = 1, y = 2, *p = &y;
  *(x = 5, p) = 7;
  *(x++, &x) += 2;
  struct P q = {3, (int[]){next(), next(), next()}};
  const char *s = (char[]){"abc"};
  const char *t = (const char[4]){'x', 'y'};
  printf("%d %d %d %s %s %zu\n", x, y, q.v[2], s, t, sizeof((int[]){1, 2}));
  int total = 0;
  for (int i = 0; i < 2; i++)
    for (int *k = (int[]){i, i + 1, -1}; *k >= 0; k++)
      total += *k;
  return total;
}
