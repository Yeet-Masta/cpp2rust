// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdio.h>
#include <stdlib.h>
static void free_text(char **p) {
  printf("free %s\n", *p ? *p : "-");
  free(*p);
}
static void left(int *p) { printf("left %d\n", *p); }
#define autofree __attribute__((cleanup(free_text)))
static char *text(char c) {
  char *p = malloc(2);
  p[0] = c, p[1] = 0;
  return p;
}
static int f(int n) {
  __attribute__((cleanup(left))) int depth = n;
  autofree char *a = text('a');
  if (n == 1)
    return depth + 10;
  for (int i = 0; i < 3; ++i) {
    autofree char *b = text('b' + i);
    if (i == 0)
      continue;
    if (n == 2)
      break;
    if (n == 3)
      goto out;
  }
  depth += 100;
  {
    autofree char *c = NULL;
  }
out:
  puts("out");
  return depth;
}
int main(void) {
  for (int n = 1; n < 5; ++n)
    printf("%d\n", f(n));
  return 0;
}
