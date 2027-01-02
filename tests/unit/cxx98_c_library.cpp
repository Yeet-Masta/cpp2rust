// ADDITIONAL_COMPILE_FLAGS: -std=gnu++98
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The C library in a program in C++98.
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
int main() {
  printf("%g %g %d %zu\n", sqrt(2.0), fabs(-1.5), abs(-3), strlen("abc"));
  char *p = (char *)malloc(4);
  strcpy(p, "ok");
  puts(p);
  free(p);
}
