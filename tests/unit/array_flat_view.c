// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdio.h>
#include <string.h>
struct p {
  int x, y;
};
struct grid {
  int id;
  int m[3][4];
  struct p q[2][2];
  int after;
};
static int sum(const int *p, int n) {
  int s = 0;
  while (n--)
    s += *p++;
  return s;
}
int main(void) {
  int x[2][3] = {{1, 2, 3}, {4, 5, 6}};
  int *flat = (int *)x, *end = flat + 6;
  for (int *i = flat; i < end; ++i)
    *i *= 2;
  printf("%d %d %td\n", sum(flat, 6), flat[4], end - flat);
  int *back = (int *)(x + 1);
  printf("%d %d\n", back[-1], *(back - 2));
  int c[2][3][4];
  for (int i = 0; i < 24; ++i)
    ((int *)c)[i] = i;
  int (*row)[4] = c[0];
  printf("%d %d %d\n", c[1][2][3], row[2][1], (*(row + 1))[2]);
  struct grid g = {1};
  int *m = (int *)g.m;
  for (int i = 0; i < 12; ++i)
    m[i] = i * i;
  struct p *q = (struct p *)g.q;
  for (int i = 0; i < 4; ++i)
    q[i].x = i, (q + i)->y = -i;
  int *y = &q[3].y;
  printf("%d %d %d %d %d\n", g.m[2][3], g.q[1][1].x, g.q[1][0].y, *y, g.after);
  int copy[6];
  memcpy(copy, x, sizeof copy);
  memcpy((int *)x + 2, copy, 2 * sizeof(int));
  printf("%d %d %d\n", x[0][2], x[1][0], copy[5]);
  char names[2][4] = {"abc", "de"};
  char *s = (char *)names;
  printf("%s %c\n", s + 4, s[5]);
  s[3] = '-';
  printf("%s %zu\n", s, strlen(s));
}
