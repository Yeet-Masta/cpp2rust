// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The offsets of members of elements of arrays and of bases.
#include <cstddef>
#include <cstdint>
#include <cstdio>
struct B {
  int b0;
  short b1[4];
};
struct D : B {
  int d;
};
struct E2 {
  char pad;
  D ds[3];
};
union U {
  uint32_t u32;
  uint16_t u16[2];
  uint8_t u8[4];
};
struct G {
  int cp;
  U var1, var2;
  struct {
    int q;
  } in[2];
  union {
    int z;
    short zz[2];
  };
};
int main(int argc, char **) {
  std::printf("%zu %zu\n", offsetof(G, var2.u16[1]), offsetof(G, in[1].q));
  std::printf("%zu %zu %zu\n", offsetof(D, b1), offsetof(D, b1[2]),
              offsetof(D, d));
  std::printf("%zu %zu\n", offsetof(E2, ds[2].b1[1]),
              offsetof(E2, ds[argc].b0));
  std::printf("%zu %zu\n", offsetof(G, zz[1]), offsetof(G, var1.u8[argc + 1]));
  D d;
  d.b1[1] = 3;
  std::printf("%d\n", d.b1[1]);
}
