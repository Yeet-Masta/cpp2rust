// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdio.h>
struct s {
  int a[3][4];
  int *p[2][2];
  struct {
    int x;
  } q[2][3];
  int k;
};
static int f(struct s *s, int i) {
  return s->a[1][i] + *s->p[1][1] + s->q[1][2].x + s->a[i][0]++ +
         (s->a[0][1] += 2);
}
int main(void) {
  struct s v = {{{1, 2, 3, 4}, {5, 6, 7, 8}}};
  v.k = 9;
  v.p[1][1] = &v.k;
  v.q[1][2].x = 3;
  printf("%d\n", f(&v, 2));
}
