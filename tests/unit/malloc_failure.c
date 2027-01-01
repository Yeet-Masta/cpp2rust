// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Allocations that are too large fail.
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
int main(int argc, char **argv) {
  size_t big = (size_t)1 << (60 + argc);
  char *p = malloc(3);
  p[1] = 7;
  errno = 0;
  printf("%d %d\n", malloc(big) == NULL, errno == ENOMEM);
  printf("%d\n", realloc(p, big) == NULL);
  printf("%d\n", calloc(big, 32) == NULL);
  printf("%d\n", aligned_alloc(64, big) == NULL);
  printf("%d\n", p[1]);
  free(p);
  p = malloc(0);
  printf("%d\n", p != NULL);
  free(p);
  return 0;
}
