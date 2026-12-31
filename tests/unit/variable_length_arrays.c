// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// ADDITIONAL_COMPILE_FLAGS: -std=gnu17
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
struct point {
  int x, y;
};
static int calls;
static int next(int n) {
  ++calls;
  return n;
}
static double sum(int n, int m, double a[n][m]);
static double sum(int n, int m, double a[n][m]) {
  double s = 0;
  for (int i = 0; i < n; ++i)
    for (int j = 0; j < m; ++j)
      s += a[i][j];
  return s;
}
static void multiply(int n, int k, int m, const int a[n][k], const int b[k][m],
                     int c[n][m]) {
  for (int i = 0; i < n; i++)
    for (int j = 0; j < m; j++) {
      c[i][j] = 0;
      for (int l = 0; l < k; l++)
        c[i][j] += a[i][l] * b[l][j];
    }
}
static size_t row_size(int n, int (*rows)[n]) {
  n = 100;
  return sizeof *rows;
}
static int reverse(const char *s) {
  size_t n = strlen(s);
  char copy[n + 1];
  for (size_t i = 0; i < n; ++i)
    copy[i] = s[n - 1 - i];
  copy[n] = 0;
  return printf("%s\n", copy);
}
static int recurse(int n) {
  int a[n + 1];
  a[n] = n;
  return n ? recurse(n - 1) + a[n] : a[0];
}
int main(void) {
  int n = 3, m = 4;
  int a[n];
  for (int i = 0; i < n; ++i)
    a[i] = i * i;
  n = 10;
  printf("%zu %zu %d %d\n", sizeof a, sizeof a / sizeof a[0], a[2], *(a + 1));
  n = 3;
  double grid[n][m];
  for (int i = 0; i < n; ++i)
    for (int j = 0; j < m; ++j)
      grid[i][j] = i * m + j;
  printf("%g %zu %zu %zu\n", sum(n, m, grid), sizeof grid, sizeof grid[0],
         sizeof grid[0][0]);
  double (*row)[m] = grid;
  ++row;
  printf("%g %g ", (*row)[1], row[1][2]);
  row++;
  printf("%g %td ", row[0][0], row - grid);
  row -= 2;
  printf("%g %d\n", **row, row == grid);
  double (*heap)[m] = malloc(sizeof(double[n][m]));
  memcpy(heap, grid, sizeof grid);
  printf("%g\n", sum(n, m, heap));
  free(heap);
  int cube[2][n][m][2];
  memset(cube, 0, sizeof cube);
  cube[1][2][3][1] = 7;
  int *flat = (int *)cube;
  printf("%zu %d %d\n", sizeof cube, flat[2 * 3 * 4 * 2 - 1],
         (&cube[1])[0][2][3][1]);
  int x[2][3] = {{1, 2, 3}, {4, 5, 6}}, y[3][2] = {{1, 0}, {0, 1}, {1, 1}},
      z[2][2];
  multiply(2, 3, 2, x, y, z);
  printf("%d %d %d %d\n", z[0][0], z[0][1], z[1][0], z[1][1]);
  printf("%zu\n", row_size(4, NULL));
  typedef int line[next(5)];
  line l1, l2;
  l1[4] = 1, l2[4] = 2;
  printf("%zu %d %d %d\n", sizeof(line), calls, l1[4], l2[4]);
  printf("%zu\n", sizeof(int[next(6)]) + calls);
  for (int i = 1; i <= 3; ++i) {
    struct point points[i];
    points[i - 1].x = i;
    points[i - 1].y = -i;
    struct point *last = &points[i - 1];
    printf("%zu %d %d ", sizeof points, last->x, points[i - 1].y);
  }
  puts("");
  reverse("variable");
  printf("%d\n", recurse(10));
  const char *names[m];
  for (int i = 0; i < m; ++i)
    names[i] = i % 2 ? "odd" : "even";
  puts(names[3]);
  int k = 0;
again:;
  int again[k + 1];
  again[k] = k;
  if (again[k] < 3) {
    ++k;
    goto again;
  }
  printf("%d %zu\n", again[k], sizeof again);
  switch (k) {
  case 3: {
    char buf[k];
    snprintf(buf, sizeof buf, "%d", 12345);
    puts(buf);
  }
  }
  __typeof__(grid) other;
  other[2][3] = 1;
  printf("%zu %g\n", sizeof other, other[2][3]);
  double (*pick)[m] = n > 2 ? grid : other;
  printf("%g\n", pick[1][1]);
  double (*fn)(int, int, double (*)[*]) = sum;
  printf("%g\n", fn(1, m, grid + 1));
  int uneven[n][3];
  uneven[2][1] = 5;
  int (*u)[3] = uneven + 2;
  printf("%d %zu\n", (*u)[1], sizeof uneven);
  return 0;
}
