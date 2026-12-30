// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdio.h>
int main(void) {
  long double x = 1.5L;
  char b[64];
  printf("%Lf %.3Le %d\n", x, x * 2, 7);
  snprintf(b, 64, "%.*Lg|%s", 5, x, "s");
  puts(b);
  long double y;
  sscanf("2.25", "%Lf", &y);
  printf("%Lg\n", y);
  fprintf(stdout, "%Lf\n", y);
}
