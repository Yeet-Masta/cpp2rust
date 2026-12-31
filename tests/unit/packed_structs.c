// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdint.h>
#include <stdio.h>
#include <string.h>
#pragma pack(push, 1)
struct H {
  uint8_t t;
  uint32_t len;
  uint16_t c;
};
#pragma pack(pop)
struct __attribute__((packed)) P {
  char a;
  double d;
  short s[2];
};
struct Al {
  char c;
  _Alignas(16) int v;
};
int main(void) {
  struct H h = {1, 0x01020304, 5};
  unsigned char b[sizeof h];
  memcpy(b, &h, sizeof h);
  for (unsigned i = 0; i < sizeof b; i++)
    printf("%02x", b[i]);
  printf(" %zu %zu %zu\n", sizeof h, sizeof(struct P), sizeof(struct Al));
  struct P p = {'x', 2.5, {3, 4}};
  p.d += 1;
  p.s[1]++;
  printf("%c %.1f %d\n", p.a, p.d, p.s[1]);
  struct H *q = &h;
  q->len++;
  uint32_t *lp = &q->len;
  printf("%u %u\n", q->len, *lp);
  struct Al al = {'c', 7};
  printf("%d %d\n", al.v, (int)((uintptr_t)&al % 16));
}
