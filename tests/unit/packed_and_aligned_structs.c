// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Structs that are both packed and aligned, in others.

#include <stddef.h>
#include <stdio.h>
struct __attribute__((packed, aligned(4))) PA {
  char a;
  short b;
  char c, d;
};
struct Hold {
  char x;
  struct PA p;
  char y;
  struct PA q[2];
};
struct __attribute__((packed)) In {
  char c;
  struct PA p;
  int i;
};
#pragma pack(push, 2)
struct Pr {
  char c;
  int i;
  double d;
};
struct HP {
  char c;
  struct Pr p;
};
#pragma pack(pop)
int main(void) {
  struct Hold h = {1, {2, 3, 4, 5}, 6, {{7, 8, 9, 10}, {11, 12, 13, 14}}};
  printf("%zu %zu %zu %zu\n", sizeof(struct PA), sizeof h, _Alignof(struct PA),
         _Alignof(struct Hold));
  printf("%zu %zu %zu\n", offsetof(struct Hold, p), offsetof(struct Hold, y),
         offsetof(struct Hold, q));
  printf("%d %d\n", h.q[1].b, h.p.d);
  printf("%zu %zu %zu %zu\n", sizeof(struct In), offsetof(struct In, i),
         sizeof(struct Pr), sizeof(struct HP));
  struct PA z = h.q[0];
  z.b = 77;
  printf("%d %d %d\n", z.b, z.c,
         ((char *)&h)[offsetof(struct Hold, q) + 5 + 3]);
  return 0;
}
