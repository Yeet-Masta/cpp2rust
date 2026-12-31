// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <ctype.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef int (*cmp)(const char *, const char *);
static cmp t[] = {strcmp};
static int (*const u[2])(int) = {toupper, tolower};
struct ops {
  void *(*al)(size_t);
  void (*fr)(void *);
  double (*m)(double);
  size_t (*len)(const char *);
};
static const struct ops o = {malloc, free, sqrt, strlen};
int main(void) {
  char *p = o.al(4);
  strcpy(p, "abc");
  printf("%d %c%c %g %zu\n", t[0]("a", "a"), u[0]('x'), u[1]('Y'), o.m(9),
         o.len(p));
  o.fr(p);
  cmp c = strcmp;
  printf("%d\n", c("b", "a") > 0);
  return 0;
}
