// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <alloca.h>
#include <stdio.h>
#include <string.h>
struct P {
  int a;
  double b;
};
int sum(int n) {
  int *a = alloca(n * sizeof(int));
  for (int i = 0; i < n; i++)
    a[i] = i * i;
  int s = 0;
  for (int i = 0; i < n; i++)
    s += a[i];
  return s;
}
int main(void) {
  printf("%d\n", sum(10));
  char *s = (char *)alloca(20);
  strcpy(s, "hello");
  printf("%s\n", s);
  struct P *p = alloca(2 * sizeof *p);
  p[1].b = 2.5;
  p[1].a = 3;
  printf("%d %g\n", p[1].a, p[1].b);
  for (int i = 0; i < 3; i++) {
    long *l = alloca(sizeof(long));
    *l = i;
    printf("%ld ", *l);
  }
  puts("");
  return 0;
}
