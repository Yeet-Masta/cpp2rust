// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdio.h>
int main(int c, char **v) {
  int a = c;
  if (a == 1 && a && !a || a > 0 || a == 7 || (a == 9 || a == 10))
    puts("x");
  int r = a || c > 3 || a < 0;
  while (a && c && r) {
    a = 0;
  }
  printf("%d %d\n", r, a || r || c);
  return 0;
}
