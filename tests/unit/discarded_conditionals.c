// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Conditional expressions whose value is not used.
#define _GNU_SOURCE
#include <sched.h>
#include <stdio.h>
#define V(x) void v##x(void)
V(1) {
  cpu_set_t c;
  CPU_ZERO(&c);
  CPU_SET(3, &c);
  printf("%d\n", CPU_COUNT(&c));
}
V(2) {
  int a = 1, b = 2;
  ({ a ? (b |= 4) : 0; });
  ({
    int z = 3;
    a ? (b += z) : 0;
  });
  (void)({ a ? (b += 1) : 0; });
  printf("%d\n", b);
}
V(3) {
  int a = 1, b = 2;
  int c = ({ a ? (b |= 4) : 0; });
  long d = ({
    int z = 1;
    !a ? 0 : (b += z);
  });
  for (({ a ? (b = 1) : 0; }); b < 5; ({ a ? ++b : 0; }))
    c++;
  printf("%d %ld %d\n", c, d, b);
}
V(4) {
  int a = 1, b = 2;
  a ? (b = 7) : 0;
  if (a)
    ({ a ? (b = 7) : 0; });
  else
    ({ 0; });
  (a, ({ a ? (b++) : 0; }));
  a ? ({ a ? (b++) : 0; }) : ({ 5; });
  printf("%d\n", b);
}
int main(void) {
  v1();
  v2();
  v3();
  v4();
}
