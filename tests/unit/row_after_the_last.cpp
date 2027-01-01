// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The address of the row after the last one is the end of the last one.
#include <cstdio>
struct G {
  int a[3];
  int b[2][3];
};
static int sum(const int *p, const int *e) {
  int s = 0;
  while (p != e)
    s += *p++;
  return s;
}
int main(int argc, char **) {
  int a[3] = {1, 2, 3};
  int n = argc + 2;
  std::printf("%d %d\n", sum(a, &a[3]), sum(a, &a[n]));
  int m[2][3] = {{1, 2, 3}, {4, 5, 6}};
  int k = argc + 1;
  std::printf("%d %d %d\n", sum(m[1], m[k]), sum(&m[1][0], &m[k][0]),
              sum(m[1], &m[1][n]));
  G g = {{1, 2, 3}, {{4, 5, 6}, {7, 8, 9}}};
  G *q = &g;
  std::printf("%d %d %d\n", sum(g.a, &g.a[n]), sum(q->b[1], q->b[k]),
              sum(&q->b[1][0], &q->b[k][0]));
}
