// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdio.h>
struct S {
  int a;
  long b;
};
typedef struct S T[2];
typedef int I[3];
typedef I J[2];
static T g;
static I gi;
static J gj;
struct H {
  T t;
  I i;
  J j;
};
int main(void) {
  T l = {{0}};
  I i = {0};
  static struct H h;
  J j;
  j[1][2] = 4;
  g[1].a = 2;
  gi[2] = 3;
  gj[1][1] = 5;
  h.t[1].b = 6;
  h.i[2] = 7;
  h.j[1][2] = 8;
  l[1].a = 9;
  printf("%d %d %d %ld %d %d %d %d %d\n", g[1].a, gi[2], gj[1][1], h.t[1].b,
         h.i[2], h.j[1][2], l[1].a, i[2], j[1][2]);
}
