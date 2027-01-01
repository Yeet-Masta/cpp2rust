// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// std::array as a member of a union, and casts to arrays of arrays.
#include <array>
#include <cstdint>
#include <cstdio>
#include <cstring>
union U {
  std::array<uint8_t, 4> b;
  uint32_t u;
};
int main() {
  U u;
  u.u = 0x01020304;
  printf("%d %d\n", u.b[0], u.b[3]);
  u.b[1] = 9;
  printf("%x\n", u.u);
  uint32_t x = 5;
  auto *a = reinterpret_cast<std::array<uint8_t, 4> *>(&x);
  (*a)[1] = 1;
  printf("%u %zu\n", x, a->size());
}
struct I {
  I() {
    int z[6] = {1, 2, 3, 4, 5, 6};
    auto *p = reinterpret_cast<std::array<std::array<int, 3>, 2> *>(z);
    (*p)[1][0]++;
    auto c = *p;
    printf("%d %d\n", z[3], c[1][1]);
    auto *q = (int (*)[2][3])z;
    printf("%d\n", (*q)[1][2]);
  }
} gi;
