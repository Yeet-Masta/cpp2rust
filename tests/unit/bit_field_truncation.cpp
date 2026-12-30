// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
struct Bits {
  unsigned a : 3;
  int b : 5;
  bool c : 1;
  unsigned long long d : 40;
  unsigned char e : 4;
  signed char f : 3;
  int g;
};
struct Init {
  unsigned a : 3;
  int b : 4 = 9;
  Init(int x) : a(x) {}
};
Bits glob;
Bits &side(int &n) {
  n++;
  return glob;
}
int main() {
  int nine = 9;
  Bits b{};
  b.a = nine;
  b.b = -3;
  b.c = true;
  printf("%d %d %d\n", b.a, b.b, b.c);
  int r = (b.a = 15);
  b.b = 17;
  printf("%d %d %d\n", r, b.a, b.b);
  b.a++;
  printf("%d ", b.a);
  b.a--;
  printf("%d ", b.a);
  printf("%d %d ", b.a++, b.b);
  printf("%d\n", ++b.a);
  b.a += 13;
  b.b *= 3;
  b.d = ~0ull;
  b.d += 2;
  b.e = 255;
  b.e <<= 1;
  b.f = 3;
  b.f++;
  printf("%d %d %llu %d %d\n", b.a, b.b, (unsigned long long)b.d, b.e, b.f);
  Bits *p = &b;
  p->a = p->b = 12;
  p->a ^= 5;
  p->b--;
  --p->b;
  printf("%d %d\n", p->a, p->b);
  Bits i{10u & 7, 3, false, 5, 6, 1, 4};
  i.a -= 6;
  printf("%d %d\n", i.a, i.g);
  Init x(nine);
  printf("%d %d\n", x.a, x.b);
  Bits l{static_cast<unsigned>(nine)};
  printf("%d\n", l.a);
  int n = 0;
  side(n).a = 12;
  side(n).a++;
  side(n).a |= 8;
  printf("%d %d\n", n, glob.a);
  for (b.a = 6; b.a; b.a++)
    printf("%d", b.a);
  printf("\n");
}
