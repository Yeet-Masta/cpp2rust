// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// #embed in initializers of arrays and aggregates.

#include <cstdio>
struct A {
  int a[40];
};
struct P {
  unsigned char b[6];
  int n;
};
static int sum(A a) {
  int s = 0;
  for (int i = 0; i < 40; ++i)
    s += a.a[i];
  return s;
}
#pragma clang diagnostic ignored "-Wc23-extensions"
static const unsigned char raw[] = {
#embed __FILE__ limit(12)
};
static int ints[] = {7,
#embed __FILE__ limit(3)
                     , 9};
int main() {
  printf("%d\n", sum({
#embed __FILE__ limit(20)
                 }));
  P p = {{
#embed __FILE__ limit(4)
         },
         5};
  for (auto x : raw)
    printf("%d ", x);
  for (auto x : ints)
    printf("%d ", x);
  printf("%zu %d %d %d\n", sizeof ints / sizeof *ints, p.b[3], p.b[4], p.n);
  A a = {{
#embed __FILE__ limit(40)
  }};
  printf("%d\n", sum(a));
}
