// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Bit-fields of unions, statics made by a macro, and arguments of va_end and of
// the sizes of array parameters with side effects.
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#define COUNTER(n)                                                             \
  static int count##n(void) {                                                  \
    static int calls = n;                                                      \
    return calls++;                                                            \
  }
#define THREE(n) COUNTER(n##1) COUNTER(n##2) COUNTER(n##3)
THREE(1)
THREE(2)
union U {
  int all;
  int low : 3;
  unsigned mid : 12;
  long long big : 40;
};
union V {
  int : 4;
};
union W {
  unsigned a : 9;
} w = {511};
typedef struct {
  char c[8];
} A8 __attribute__((aligned(8)));
char pad0;
A8 a8;
_Alignas(64) char buf[3];
static int sum(int n, ...) {
  va_list lists[2], *p = lists;
  va_start(lists[0], n);
  int s = 0;
  while (n--)
    s += va_arg(*p, int);
  va_end(*p++);
  return s * 10 + (int)(p - lists);
}
static int vla(int a, int b[a++], int c, int d[c++]) { return a * 10 + c; }
int main(void) {
  count11();
  count11();
  count12();
  printf("%d %d %d %d\n", count11(), count12(), count13(), count21());
  union U u = {.all = 0x12345};
  printf("%d %u\n", u.low, u.mid);
  u.low = 2;
  u.mid += 1;
  printf("%x %d %u %zu\n", u.all, u.low, u.mid, sizeof u);
  union U t = {.low = -1};
  printf("%d %zu %u %zu\n", t.low, sizeof(union V), w.a, sizeof w);
  int x = 5;
  if (strlen("hello" + (x++, 1)) != 4)
    puts("bad");
  printf("%d\n", x);
  A8 l8;
  printf("%d %d\n", (int)((uintptr_t)&a8 % 8), (int)((uintptr_t)&l8 % 8));
  buf[1] = 'b';
  printf("%c\n", buf[1]);
  printf("%d\n", sum(3, 1, 2, 3));
  int e[10];
  printf("%d\n", vla(1, e, 1, e));
  return 0;
}
