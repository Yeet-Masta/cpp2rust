// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Unions initialised through an array.
#include <stdio.h>
union A {
  unsigned char v[8];
  long a;
};
union B {
  short m[2][3];
  int k;
};
union C {
  struct {
    int x, y;
  } p[2];
  char c;
};
union D {
  unsigned char v[8];
  long a;
} gd = {{1, 2, 3}};
static union B gb = {{{1, 2, 3}, {4, 5, 6}}};
int main(void) {
  union A a = {{1, 2, 3, [5] = 9}};
  union B b = {{{1, 2, 3}, {4, 5, 6}}};
  union C c = {{{1, 2}, {3, 4}}};
  union {
    char s[6];
    int i;
  } s = {"hello"};
  printf("%lx %d %d %s\n", a.a, b.m[1][2], c.p[1].y, s.s);
  printf("%lx %d\n", gd.a, gb.m[1][1]);
  a = (union A){{7}};
  printf("%lx\n", a.a);
  return 0;
}
