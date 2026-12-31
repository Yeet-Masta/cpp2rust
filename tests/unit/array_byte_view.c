// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdio.h>
#include <string.h>
int main(void) {
  int x[2][3] = {{1, 2, 3}, {4, 5, 6}};
  char *b = (char *)x;
  b[16] = 77;
  memset(&x[0][1], 0, 8);
  unsigned *u = (unsigned *)&x;
  printf("%d %u\n", x[1][1], u[5]);
}
