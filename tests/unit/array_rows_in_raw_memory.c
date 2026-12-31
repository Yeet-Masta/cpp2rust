// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Rows of an array that are copied to allocated memory.

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
  int a[2][3] = {{1, 2, 3}, {4, 5, 6}};
  int (*p)[3] = malloc(sizeof a);
  memcpy(p, a, sizeof a);
  printf("%d %d\n", p[1][2], (*(p + 1))[0]);
  p[0][1] = 9;
  memcpy(a, p, sizeof a);
  printf("%d %d\n", a[0][1], a[1][1]);
  free(p);
  return 0;
}
