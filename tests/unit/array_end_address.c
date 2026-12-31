// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdio.h>
struct s {
  int v[3];
  int w;
};
int main(void) {
  int a[4] = {1, 2, 3, 4}, m[2][3] = {{1, 2, 3}, {4, 5, 6}};
  int *e = &a[4];
  const int *ce = &a[4];
  const void *v = &a[4];
  void *w = &a[4];
  char *c = (char *)&a[4];
  struct s s = {{1, 2, 3}, 4}, t[2];
  int *se = &s.v[3];
  void *sv = &s.v[3];
  struct s *te = &t[2];
  void *tv = &t[2];
  int *me = &m[0][3];
  void *mv = &m[1][3];
  int (*row)[3] = &m[2];
  printf("%td %td %td %td\n", e - a, ce - a, (int *)v - a, (int *)w - a);
  printf("%td %td %td\n", c - (char *)a, se - s.v, (int *)sv - s.v);
  printf("%td %td %td %td %td\n", te - t, (struct s *)tv - t, me - m[0],
         (int *)mv - m[1], row - m);
  int sum = 0;
  for (int *p = a; p != &a[4]; ++p)
    sum += *p;
  for (int *p = a; (void *)p < (void *)&a[4]; ++p)
    sum += *p;
  printf("%d\n", sum);
  return 0;
}
