// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Constants out of the range of their type, and initialisers of ranges.
#include <stdio.h>
#include <string.h>
typedef unsigned int __attribute__((mode(QI))) int08_t;
typedef union {
  int08_t v[88];
  long a;
} a8_t;
static void one(void) {
  static a8_t dst = {{[0 ... 87] = 0xaa}};
  __builtin_memset(dst.v + 8 + 1, 0, 3);
  for (int i = 0; i < 16; i++)
    printf("%x ", dst.v[i]);
  puts("");
}
static int foo(int p1, short p2) { return p1 / p2; }
int main(void) {
  one();
  printf("%d\n", foo(7, (0, 35536)));
  printf("%d %d\n", (char)0xf234, (short)-70000);
  unsigned short s = 70000;
  printf("%d\n", s);
  return 0;
}
