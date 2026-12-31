// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// ADDITIONAL_COMPILE_FLAGS: -std=c23
#include <limits.h>
#include <stdio.h>
typedef unsigned _BitInt(12) u12;
typedef _BitInt(7) i7;
struct packed {
  u12 a;
  i7 b;
  unsigned _BitInt(3) f : 2;
};
static u12 step(u12 x) { return x * 5u + 1; }
int main() {
  u12 a = 4095;
  a++;
  printf("%u ", (unsigned)a);
  a--;
  printf("%u ", (unsigned)a);
  a += 10;
  printf("%u ", (unsigned)a);
  a = -a;
  printf("%u ", (unsigned)a);
  a = ~a;
  printf("%u ", (unsigned)a);
  a <<= 3;
  printf("%u ", (unsigned)a);
  a = (u12)(a * a) - (u12)1;
  printf("%u\n", (unsigned)a);
  i7 b = (i7)100;
  printf("%d ", (int)b);
  b = (i7)-65;
  printf("%d ", (int)b);
  b >>= 2;
  printf("%d\n", (int)b);
  unsigned _BitInt(100) big = 1;
  big <<= 99;
  big += big - 1;
  printf("%llx %llx\n", (unsigned long long)(big >> 64),
         (unsigned long long)big);
  big += 1;
  printf("%d\n", big == 0);
  struct packed s = {4000, -3, 3};
  s.a += 200;
  s.b -= 1;
  printf("%u %d %u\n", (unsigned)s.a, (int)s.b, (unsigned)s.f);
  u12 list[3] = {1, 2, 4095};
  for (int i = 0; i < 3; ++i)
    list[i] = step(list[i]);
  u12 *p = &list[2];
  *p -= 1;
  printf("%u %u %u\n", (unsigned)list[0], (unsigned)list[1], (unsigned)*p);
  auto lit = 5wb;
  auto ulit = 13uwb;
  printf("%zu %zu %d %d\n", sizeof(u12), sizeof(_BitInt(70)), (int)(lit + 1wb),
         (int)(ulit * 2uwb));
  printf("%d %d\n", a > 5, (u12)5 == 5);
  switch (list[0]) {
  case 6:
    puts("six");
    break;
  default:
    puts("other");
  }
  double d = a;
  u12 from = (u12)99.5;
  printf("%g %u %d\n", d, (unsigned)from, BITINT_MAXWIDTH >= 128);
  return 0;
}
