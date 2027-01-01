// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Functions on bytes that go over several rows of an array of arrays.
#include <stdio.h>
#include <string.h>
char a[2][3] = {"123", "xyz"};
int g[3][2] = {{1, 2}, {3, 4}, {5, 6}};
int main(void) {
  char b[6];
  int h[6];
  memcpy(b, a, 6);
  printf("%.6s\n", b);
  memcpy(h, g, sizeof g);
  printf("%d\n", h[5]);
  memcpy(h, g, 3 * sizeof(int));
  printf("%d\n", h[2]);
  memcpy(g, h, 5 * sizeof(int));
  memset(g, 0, 3 * sizeof(int));
  printf("%d %d\n", g[1][0], g[1][1]);
  memset(g, 0, sizeof g);
  printf("%d\n", g[2][1]);
  memcpy(b, a, 4);
  return b[3] != 'x';
}
